## 2026-04-19 - Consolidate scalar queries in rusqlite
**Learning:** Consolidating independent 'SELECT COUNT(*)' queries into a single query using subqueries reduces database round-trips and mutex lock contention in 'rusqlite' repositories.
**Action:** Always combine independent scalar queries into a single statement when using Arc<Mutex<Connection>> instead of attempting to parallelize them with Tokio.
