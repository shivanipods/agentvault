
## 2024-05-18 - Consolidate SQLite COUNT queries for Performance
**Learning:** In rusqlite codebases using `Arc<Mutex<Connection>>`, parallelizing reads with concurrent Tokio tasks is ineffective due to the mutex lock serializing operations.
**Action:** When querying multiple aggregate values (like independent `COUNT`s), combine them into a single SQL statement using scalar subqueries in the `SELECT` clause to minimize database round-trips and lock contention duration.
