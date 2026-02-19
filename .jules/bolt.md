## 2025-02-18 - [Repository Lock Contention]
**Learning:** The `Repository` pattern in this codebase uses `Arc<Mutex<rusqlite::Connection>>`. Aggregated methods like `get_analytics_summary` that call multiple other repository methods were acquiring and releasing the lock multiple times (4+), creating unnecessary contention and overhead.
**Action:** For aggregated methods, always extract the query logic into private static methods that accept `&Connection`. This allows the public aggregated method to acquire the lock ONCE and reuse the connection reference for all sub-queries.
