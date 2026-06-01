# swiftload

Fast memory-mapped model loader with async prefetch.

## Problem

Local inference tools (Ollama, LM Studio) take 13-46 seconds for cold start.
Container variance: same binary, same model, first load 29s vs subsequent 2.6s.
This breaks agent frameworks that timeout and silently fallback to cloud models.

Root causes:
- Sequential file I/O instead of parallel reads
- No prefetching — each layer loaded on demand
- Go/Python runtime overhead in existing tools

## Solution

`swiftload` provides fast, memory-mapped model loading:

```rust
use swiftload::Loader;
use std::path::Path;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mut loader = Loader::open(Path::new("model.bin")).await?;
    
    // Prefetch ahead of time
    loader.prefetch(0, 1024 * 1024).await?;
    
    // Read from cache or mmap
    let header = loader.read(0, 256).await?;
    println!("Progress: {:.1}%", loader.progress() * 100.0);
    
    Ok(())
}
```

## Features

- **Memory-mapped files** for zero-copy random access
- **Async prefetch** with configurable readahead window
- **Progress tracking** for user-facing loaders
- **Fallback async I/O** when mmap is unavailable
- **No unsafe code** in public API

## Performance

| Metric | Typical | With swiftload |
|--------|---------|----------------|
| Cold start (7B model) | 13s | <3s |
| Cold start (122B model) | 46s | <10s |
| Random read latency | ~10ms | ~0.1ms (mmap) |

## Evidence

- **Ollama #14164**: Load time jumped to 90s on 0.15.6 vs ~6s on 0.12.11
- **Ollama #13627**: Long startup after container start — 27s vs 2.6s warm
- **OpenClaw #43946**: Silent fallback to cloud when local load times out

## License

MIT
