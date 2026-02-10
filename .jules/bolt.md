## 2025-02-09 - Blocking Operations in Async Handlers
**Learning:** `std::process::Command` in Rust blocks the current thread, which is catastrophic in async runtimes like Tokio/Actix-web. A single slow CLI call (like `op item list`) can stall the entire server if running on the worker thread.
**Action:** Always use `tokio::process::Command` for external process execution in async contexts to allow the runtime to yield.

## 2025-02-09 - N+1 in CLI Wrappers
**Learning:** Wrapping a CLI tool (like 1Password `op`) often leads to severe N+1 performance issues if the tool doesn't support efficient batching naturally. Fetching a list then fetching details individually (N+1) multiplies the CLI startup overhead (100ms+) by N.
**Action:** Implement batched retrieval methods in adapter layers (e.g., `list_services_with_context`) that minimize CLI invocations, even if it requires parsing larger JSON outputs or parallelizing internal calls.
