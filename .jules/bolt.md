
## 2024-05-14 - React Re-render Performance Issue in AnalyticsView
**Learning:** Found O(N*M) performance issue in `AnalyticsView` where `.filter().reduce()` was used repeatedly during rendering loop `analytics.active_agents.map` and `analytics.top_services.map` with `analytics.recent_activity`. The React code executed filtering arrays for each map iteration leading to quadratic complexity.
**Action:** Use `useMemo` hook to precompute aggregated values once whenever the `analytics` array is updated, which allows mapping iteration to achieve O(N) linear time lookup efficiency via mapping properties.
