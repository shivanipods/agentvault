## 2026-04-23 - AnalyticsView Re-render Optimization
**Learning:** In React components like AnalyticsView, nested `.filter().reduce()` loops inside `.map()` functions over large un-paginated data sets (like `analytics.recent_activity`) cause severe performance degradation (O(N*M) complexity) on every render.
**Action:** Use `useMemo` to precompute complex array aggregations outside of the render loops, reducing complexity to O(A) by processing logs once.
