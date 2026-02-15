## 2025-02-15 - OnePasswordAdapter Optimization
**Learning:** External CLI calls (like `op item list`) are extremely expensive (100ms+) and blocking in async context if using `std::process::Command`. They also lead to N+1 problems when called inside loops (like `get_context` for each service).
**Action:** Always use `tokio::process::Command` in async contexts. Implement aggressive caching for list operations (e.g. `get_all_items` with 60s TTL) to serve individual item lookups from memory instead of hitting the CLI repeatedly.
