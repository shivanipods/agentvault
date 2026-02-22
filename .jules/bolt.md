## 2026-02-22 - Rusqlite Option Handling with LEFT JOIN
**Learning:** When using `LEFT JOIN` and aggregating columns (e.g., `GROUP_CONCAT`), the result can be `NULL` if no rows match. `rusqlite` will panic with `InvalidColumnType` if you try to map this to `String` instead of `Option<String>`, even if the column is logically a string.
**Action:** Always map nullable columns or potential `NULL` results from `LEFT JOIN` to `Option<T>` in `rusqlite` query maps, then handle the `None` case explicitly.
