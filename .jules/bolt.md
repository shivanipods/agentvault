## 2024-05-18 - Optimize AnalyticsView Aggregation Complexity
**Learning:** Nested array aggregations (`.filter().reduce()`) inside `.map()` loops in React components cause severe O(N*M) performance bottlenecks during rendering, particularly noticeable in dashboard views fetching large analytics logs.
**Action:** Use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`) in a single O(N) iteration, replacing nested loop aggregations with O(1) property access to optimize UI performance and reduce CPU overhead.
