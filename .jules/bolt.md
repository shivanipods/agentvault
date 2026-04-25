## 2026-04-25 - Unblocking Async Executor
**Learning:** Using synchronous std::process::Command in an async context blocks the executor thread, degrading performance. Migrating to tokio::process::Command unblocks the executor, reducing total latency for multiple concurrent calls.
**Action:** Always prefer async I/O and async process execution like tokio::process::Command within async contexts to avoid blocking the executor.
