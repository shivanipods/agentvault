## 2025-02-18 - Async CLI Execution & Caching
**Learning:** `std::process::Command` in Rust blocks the async runtime thread, causing severe performance degradation in high-concurrency scenarios like Tauri commands. `tokio::process::Command` is required for non-blocking execution.
**Action:** Always verify `Command` usage in async functions. If implementing caching for expensive external calls, use `tokio::sync::RwLock` to avoid blocking across await points and implement double-checked locking to prevent cache stampedes.
