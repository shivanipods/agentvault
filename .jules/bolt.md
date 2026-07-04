## 2024-05-24 - Pre-calculate derived metrics to avoid O(N*M) bottlenecks
**Learning:** Found an O(N*M) rendering bottleneck in `AnalyticsView` where multiple inner array `.filter()` and `.reduce()` operations ran within the `.map()` loops for top agents and services.
**Action:** Pre-calculate these metrics into HashMaps (`Record<string, number>`) using `useMemo` so that the render loops can simply do an O(1) property lookup instead of repeating O(N) filtering.
