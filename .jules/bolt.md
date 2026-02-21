## 2025-05-18 - SQLite LIMIT Binding Surprise
**Learning:** Binding `Option<i64>` to a `LIMIT ?` clause in SQLite via `rusqlite` can cause a `TypeMismatch` error (code 20), even if the value is `Some(n)`. This might be due to how the parameter is inferred or bound in specific contexts.
**Action:** explicitly unwrap optional limits to `i64` (using `-1` for no limit) before binding to `LIMIT` clauses to ensure strictly integer binding.
