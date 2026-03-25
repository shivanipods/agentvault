## 2024-05-24 - Consolidate Independent Aggregate Queries
**Learning:** Using `rusqlite` with SQLite, running multiple independent `COUNT(*)` queries sequentially in the same function increases database round-trips and extends the duration a mutex lock is held.
**Action:** When calculating multiple independent scalar aggregates, bundle them into a single `SELECT (SELECT ...), (SELECT ...)` query using subqueries to minimize lock contention and round-trips.
