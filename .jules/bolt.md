## 2026-02-23 - Async CLI Wrappers
**Learning:** External CLI tools (like `op`) must be wrapped with `tokio::process::Command` in async Rust servers to prevent blocking worker threads, and expensive operations like list enumeration must be cached.
**Action:** Audit all external process executions for blocking behavior and implement caching for repeated queries.
