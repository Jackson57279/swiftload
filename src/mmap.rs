//! Memory-mapped file region with safe access.

use std::ops::Range;

/// A memory-mapped region of a file.
///
/// Provides safe, bounds-checked access to mapped memory.
pub struct MmapRegion {
    mmap: memmap2::Mmap,
    offset: usize,
    len: usize,
}

impl MmapRegion {
    /// Create a new memory-mapped region from a file.
    ///
    /// Maps `len` bytes starting at `offset` in the file.
    pub fn map_file(
        file: &std::fs::File,
        offset: usize,
        len: usize,
    ) -> std::io::Result<Self> {
        let mmap = unsafe { memmap2::MmapOptions::new().offset(offset as u64).len(len).map(file)? };
        Ok(Self { mmap, offset, len })
    }

    /// Read bytes from the mapped region.
    ///
    /// Returns `None` if the range is out of bounds.
    pub fn read(&self, range: Range<usize>) -> Option<&[u8]> {
        if range.end > self.len {
            return None;
        }
        Some(&self.mmap[range])
    }

    /// Total mapped length.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Is the mapping empty?
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Offset in the original file.
    pub fn offset(&self) -> usize {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_mmap_basic() {
        let mut tmpfile = tempfile::NamedTempFile::new().unwrap();
        tmpfile.write_all(b"hello world").unwrap();
        tmpfile.flush().unwrap();

        let region = MmapRegion::map_file(tmpfile.as_file(), 0, 11).unwrap();
        assert_eq!(region.read(0..5), Some(b"hello".as_slice()));
        assert_eq!(region.read(6..11), Some(b"world".as_slice()));
        assert_eq!(region.read(0..100), None);
    }
}
