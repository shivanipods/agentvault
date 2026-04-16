## 2024-05-30 - Database Read Consolidation
**Learning:** Consolidating multiple independent 'SELECT COUNT(*)' queries into a single query using subqueries in the 'SELECT' clause is a verified performance optimization for 'rusqlite' repositories in this codebase, reducing database round-trips and mutex lock contention.
**Action:** When performing multiple count aggregations across different tables in a synchronous locked context, batch them into a single query instead of making separate database calls.
