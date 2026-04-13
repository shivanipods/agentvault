## 2024-05-15 - Consolidate rusqlite count queries
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause (e.g., 'SELECT (SELECT COUNT(*) FROM agents), (SELECT COUNT(*) FROM access_logs)...') is a verified performance optimization for 'rusqlite' repositories in this codebase, reducing database round-trips and mutex lock contention.
**Action:** Use consolidated subqueries instead of multiple sequential queries when fetching multiple distinct counts or aggregations from different tables in the same operation.
