## 2024-03-04 - React Render Performance bottleneck
**Learning:** Found a specific pattern in `AnalyticsView` where aggregating values via array methods (`.filter` and `.reduce`) inside `.map` loops during render leads to severe O(N^2) complexity, causing significant performance degradation on the analytics dashboard when a large number of activities are recorded.
**Action:** Always precompute these aggregations using `useMemo` outside of `.map()` loops to map data into O(1) lookup dictionaries.
