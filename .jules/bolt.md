# Bolt's Journal ⚡

## 2024-05-22 - Blocking Command in Async Context
**Learning:** Using `std::process::Command` inside an `async` function (like an Actix handler or async trait method) blocks the OS thread running the executor. In a single-threaded or small thread-pool runtime, this serializes all concurrent requests that hit this path, negating the benefits of async I/O.
**Action:** Always verify that subprocess spawning in async Rust uses `tokio::process::Command` and `.await`s the result, rather than blocking.
