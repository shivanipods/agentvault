## 2024-03-24 - Precompute complex aggregations out of map loops
**Learning:** React component maps rendering lists with expensive aggregations per item can easily hit an O(N*M) performance cliff when computing values for each item by iterating over other large datasets (e.g. `analytics.recent_activity`).
**Action:** When calculating sub-group metrics in a UI, use a single `useMemo` pass to precalculate grouped subtotals into hash maps or Records, then have each rendered item simply index into its O(1) precomputed sum instead of re-filtering and re-reducing per item.
