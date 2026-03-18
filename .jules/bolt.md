## 2024-03-18 - Optimized `COUNT(*)` queries in repository

**Learning:** Consolidating multiple independent `COUNT(*)` queries into a single query using subqueries in the `SELECT` clause (e.g., `SELECT (SELECT COUNT(*) FROM agents), ...`) is an effective performance optimization for `rusqlite` repositories in this codebase. It significantly reduces database round-trips and mutex lock contention.

**Action:** Look for opportunities to consolidate independent queries using subqueries when fetching aggregated statistics or multiple independent metrics from the database.