## 2024-05-23 - Async Command Execution
**Learning:** `std::process::Command` blocks the async runtime thread in Rust (tokio), causing severe performance degradation in high-throughput scenarios like API servers.
**Action:** Always use `tokio::process::Command` in async contexts to ensure non-blocking execution.

## 2024-05-23 - 1Password CLI Performance
**Learning:** `op item list` and `op item get` are expensive operations (hundreds of milliseconds). N+1 queries using these commands make the application unusable.
**Action:** Cache the result of `op item list` and perform lookups in-memory whenever possible.
