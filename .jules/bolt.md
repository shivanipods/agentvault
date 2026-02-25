## 2024-05-22 - Rusqlite Optional Limit and Group Concat
**Learning:** When using `rusqlite` with SQLite:
1. Binding `Option<i64>` to `LIMIT ?` works best when explicitly unwrapped to `-1` (for no limit) if `None`, rather than relying on `NULL` binding, to avoid potential type inference issues.
2. `GROUP_CONCAT` returns `NULL` (not empty string) when the group is empty (e.g., via `LEFT JOIN`). Rust code must map this column to `Option<String>` and handle the `None` case, otherwise `row.get::<_, String>(i)` returns an `InvalidColumnType` error.

**Action:** Always wrap `GROUP_CONCAT` columns in `Option<String>` and verify `LIMIT` bindings with explicit values.
