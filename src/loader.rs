//! High-level loader combining mmap and prefetch.

use crate::mmap::MmapRegion;
use crate::prefetch::Prefetcher;
use std::path::{Path, PathBuf};

/// A fast model loader combining memory-mapping and async prefetch.
///
/// This is the main type exported by `swiftload`. It provides:
///
/// - `open` — open a file for loading
/// - `read` — read a region (from prefetch cache or mmap)
/// - `prefetch` — async prefetch a region
/// - `progress` — track loading progress
///
/// # Example
/// ```
/// use swiftload::Loader;
/// use std::path::Path;
///
/// # async {
/// let mut loader = Loader::open(Path::new("/dev/null")).await.unwrap();
/// let data = loader.read(0, 1024).await.unwrap();
/// # };
/// ```
pub struct Loader {
    path: PathBuf,
    mmap: Option<MmapRegion>,
    prefetcher: Prefetcher,
    total_loaded: usize,
    file_size: usize,
}

impl Loader {
    /// Open a file for loading.
    pub async fn open(path: &Path) -> std::io::Result<Self> {
        let metadata = tokio::fs::metadata(path).await?;
        let file_size = metadata.len() as usize;

        // Memory-map the entire file for fast random access
        let file = std::fs::File::open(path)?;
        let mmap = if file_size > 0 {
            Some(MmapRegion::map_file(&file, 0, file_size)?)
        } else {
            None
        };

        Ok(Self {
            path: path.to_path_buf(),
            mmap,
            prefetcher: Prefetcher::new(1024 * 1024 * 100), // 100MB readahead
            total_loaded: 0,
            file_size,
        })
    }

    /// Read bytes from the file.
    ///
    /// First checks the prefetch cache, then falls back to mmap.
    pub async fn read(
        &mut self,
        offset: usize,
        len: usize,
    ) -> std::io::Result<Vec<u8>> {
        // Check prefetch cache first
        if let Some(data) = self.prefetcher.read(offset, len) {
            self.total_loaded += len;
            return Ok(data);
        }

        // Fall back to mmap
        if let Some(ref mmap) = self.mmap {
            if let Some(data) = mmap.read(offset..offset + len) {
                self.total_loaded += len;
                return Ok(data.to_vec());
            }
        }

        // Last resort: async read
        let data = tokio::fs::read(&self.path).await?;
        if offset + len <= data.len() {
            self.total_loaded += len;
            Ok(data[offset..offset + len].to_vec())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "read beyond file end",
            ))
        }
    }

    /// Prefetch a region asynchronously.
    pub async fn prefetch(
        &mut self,
        offset: usize,
        len: usize,
    ) -> std::io::Result<()> {
        self.prefetcher.prefetch(&self.path, offset, len).await
    }

    /// Total bytes loaded so far.
    pub fn total_loaded(&self) -> usize {
        self.total_loaded
    }

    /// Total file size.
    pub fn file_size(&self) -> usize {
        self.file_size
    }

    /// Loading progress as a fraction [0.0, 1.0].
    pub fn progress(&self) -> f64 {
        if self.file_size == 0 {
            1.0
        } else {
            (self.total_loaded as f64) / (self.file_size as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[tokio::test]
    async fn test_loader_basic() {
        let mut tmpfile = tempfile::NamedTempFile::new().unwrap();
        tmpfile.write_all(b"hello world").unwrap();
        tmpfile.flush().unwrap();

        let mut loader = Loader::open(tmpfile.path()).await.unwrap();
        assert_eq!(loader.file_size(), 11);

        let data = loader.read(0, 5).await.unwrap();
        assert_eq!(data, b"hello");

        let data = loader.read(6, 5).await.unwrap();
        assert_eq!(data, b"world");

        assert_eq!(loader.total_loaded(), 10);
        assert!(loader.progress() > 0.0);
    }

    #[tokio::test]
    async fn test_loader_prefetch() {
        let mut tmpfile = tempfile::NamedTempFile::new().unwrap();
        tmpfile.write_all(b"test data for prefetch").unwrap();
        tmpfile.flush().unwrap();

        let mut loader = Loader::open(tmpfile.path()).await.unwrap();
        loader.prefetch(0, 22).await.unwrap();

        let data = loader.read(0, 4).await.unwrap();
        assert_eq!(data, b"test");
    }
}
