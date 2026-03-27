## 2024-05-24 - Consolidate Multiple Independent COUNT queries
**Learning:** Performing multiple independent `SELECT COUNT(*)` queries sequentially causes unnecessary database round-trips and extends mutex lock contention in `rusqlite` SQLite repositories.
**Action:** When gathering multiple distinct aggregate metrics, consolidate them into a single query using subqueries in the `SELECT` clause (e.g., `SELECT (SELECT COUNT(*) FROM a), (SELECT COUNT(*) FROM b)`), which reduces overhead and lock duration.
