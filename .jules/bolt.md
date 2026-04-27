## 2026-04-27 - Optimize O(N*M) Array Aggregation in AnalyticsView
**Learning:** Computing maximums inside array map functions with nested filters causes O(N*M) re-evaluations, leading to significant performance degradation on large datasets.
**Action:** Use useMemo to precompute aggregations into lookup maps via a single O(N) iteration, removing complex logic from render functions.
