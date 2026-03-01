## 2024-03-01 - [Expensive Computations in Render]
**Learning:** Calculating `maxSpending` inside the map function leads to nested O(N^2) complexity in `AnalyticsView`.
**Action:** Precompute aggregations using `useMemo` to keep React components fast.
