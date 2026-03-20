## 2024-05-18 - [Optimize Analytics Aggregation]
**Learning:** In React components like `AnalyticsView`, computing aggregated metrics (e.g., total spending, agent spending) using `.filter().reduce()` inside `.map()` loops causes O(N*M) complexity (where N is number of top items and M is number of activities), which heavily degrades rendering performance as data grows.
**Action:** Always precompute aggregations in a single O(N) pass outside rendering loops using `useMemo`, and map the results to O(1) dictionary lookups.
