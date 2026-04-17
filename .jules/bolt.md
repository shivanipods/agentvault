## 2024-05-20 - Consolidate sqlite queries
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause (e.g., 'SELECT (SELECT COUNT(*) FROM agents), (SELECT COUNT(*) FROM access_logs)...') is a verified performance optimization for 'rusqlite' repositories in this codebase, reducing database round-trips and mutex lock contention.
**Action:** Combine multiple independent scalar queries into a single query when possible.
