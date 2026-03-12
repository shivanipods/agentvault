
## 2024-05-15 - [Analytics Rendering Optimization]
**Learning:** Complex array aggregations inside React component render loops (especially map/reduce for calculating sub-totals like agent/service spending in `AnalyticsView` in `App.tsx`) cause O(N*M) time complexity during every render.
**Action:** Use `useMemo` to pre-calculate lookups once when data changes rather than inline mapping. Ensure division by zero is handled properly when calculating percentages (e.g. `maxSpending > 0`).
