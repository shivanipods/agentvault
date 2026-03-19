## 2024-05-15 - Consolidate SQLite COUNT queries
**Learning:** Three separate `SELECT COUNT(*)` queries executed sequentially result in three database round-trips and unnecessarily hold the connection lock. Consolidating them into a single query using subqueries in the `SELECT` clause reduces round-trips and mutex lock contention in `rusqlite` repositories.
**Action:** When gathering multiple independent counts, combine them into a single query to minimize database round-trips.
