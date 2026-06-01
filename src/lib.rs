#![warn(missing_docs)]

//! Swiftload — Fast memory-mapped model loader with async prefetch.
//!
//! Local inference tools take 13-46 seconds for cold start. Container
//! variance: same binary, same model, first load 29s vs subsequent 2.6s.
//! This library provides fast, memory-mapped model loading with async
//! prefetch to eliminate cold-start latency.
//!
//! # Example
//! ```
//! use swiftload::Loader;
//! use std::path::Path;
//!
//! # async {
//! let mut loader = Loader::open(Path::new("/dev/null")).await.unwrap();
//! let data = loader.read(0, 1024).await.unwrap();
//! # };
//! ```

mod loader;
mod mmap;
mod prefetch;

pub use loader::Loader;
pub use mmap::MmapRegion;
pub use prefetch::Prefetcher;
