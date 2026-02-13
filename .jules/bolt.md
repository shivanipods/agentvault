## 2026-02-13 - Blocking Command Execution
**Learning:** Using `std::process::Command` in async Actix handlers blocks the runtime thread, causing significant throughput degradation when concurrent requests are made.
**Action:** Always use `tokio::process::Command` for external process execution in async contexts.
