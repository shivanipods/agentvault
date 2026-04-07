## 2026-04-07 - Consolidating SQLite COUNT Queries
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause (e.g., 'SELECT (SELECT COUNT(*) FROM agents), (SELECT COUNT(*) FROM access_logs)...') is a verified performance optimization for 'rusqlite' repositories in this codebase, reducing database round-trips and mutex lock contention.
**Action:** Always look for opportunities to batch independent aggregate queries into a single query to reduce database round-trips and mutex lock contention.
