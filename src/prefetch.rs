//! Async prefetching with configurable readahead.

use std::collections::VecDeque;
use std::path::Path;

/// An async prefetcher that reads file regions ahead of time.
///
/// Maintains a sliding window of prefetched chunks to hide I/O latency.
pub struct Prefetcher {
    readahead: usize,
    queue: VecDeque<PrefetchChunk>,
}

struct PrefetchChunk {
    offset: usize,
    data: Vec<u8>,
}

impl Prefetcher {
    /// Create a new prefetcher with the given readahead window in bytes.
    pub fn new(readahead: usize) -> Self {
        Self {
            readahead,
            queue: VecDeque::new(),
        }
    }

    /// Prefetch a region of the file asynchronously.
    pub async fn prefetch(
        &mut self,
        path: &Path,
        offset: usize,
        len: usize,
    ) -> std::io::Result<()> {
        let data = tokio::fs::read(path).await?;
        if offset + len <= data.len() {
            let chunk = PrefetchChunk {
                offset,
                data: data[offset..offset + len].to_vec(),
            };
            self.queue.push_back(chunk);

            // Trim queue to stay within readahead budget
            while self.total_size() > self.readahead && self.queue.len() > 1 {
                self.queue.pop_front();
            }
        }
        Ok(())
    }

    /// Check if a region is already prefetched.
    pub fn is_prefetched(
        &self,
        offset: usize,
        len: usize,
    ) -> bool {
        self.queue.iter().any(|chunk| {
            chunk.offset <= offset && chunk.offset + chunk.data.len() >= offset + len
        })
    }

    /// Read from prefetched data if available.
    pub fn read(&self, offset: usize, len: usize) -> Option<Vec<u8>> {
        for chunk in &self.queue {
            if chunk.offset <= offset && chunk.offset + chunk.data.len() >= offset + len {
                let start = offset - chunk.offset;
                return Some(chunk.data[start..start + len].to_vec());
            }
        }
        None
    }

    fn total_size(&self) -> usize {
        self.queue.iter().map(|c| c.data.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[tokio::test]
    async fn test_prefetch_basic() {
        let mut tmpfile = tempfile::NamedTempFile::new().unwrap();
        tmpfile.write_all(b"hello world test data").unwrap();
        tmpfile.flush().unwrap();

        let mut prefetcher = Prefetcher::new(1024);
        prefetcher
            .prefetch(tmpfile.path(), 0, 21)
            .await
            .unwrap();

        assert!(prefetcher.is_prefetched(0, 5));
        assert_eq!(prefetcher.read(0, 5), Some(b"hello".to_vec()));
        assert_eq!(prefetcher.read(6, 5), Some(b"world".to_vec()));
    }
}
