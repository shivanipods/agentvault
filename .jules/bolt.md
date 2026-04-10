## 2024-05-16 - Combine Count Queries
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause (e.g., 'SELECT (SELECT COUNT(*) FROM agents), (SELECT COUNT(*) FROM access_logs)...') is a verified performance optimization for 'rusqlite' repositories in this codebase, reducing database round-trips and mutex lock contention.
**Action:** Use this pattern to improve `get_analytics_summary` in `src/db/repository.rs` which currently makes 3 separate database queries under a lock.
