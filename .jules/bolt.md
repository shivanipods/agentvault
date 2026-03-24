## 2024-05-28 - Consolidating Multiple COUNT queries into a Single Query in rusqlite
**Learning:** Performing multiple independent `SELECT COUNT(*)` queries sequentially causes unnecessary database round-trips and keeps the mutex lock held longer than necessary, causing contention.
**Action:** Use a single query with subqueries in the `SELECT` clause (e.g., `SELECT (SELECT COUNT(*) FROM a), (SELECT COUNT(*) FROM b)`) to retrieve all counts in a single database round-trip, optimizing latency and lock duration.
