## 2024-05-24 - Consolidate SQLite COUNT queries
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause reduces database round-trips and mutex lock contention in the rusqlite codebase.
**Action:** When aggregating multiple independent metrics in SQLite, always try to use a single query with subqueries instead of multiple individual queries, especially when holding a mutex lock.
