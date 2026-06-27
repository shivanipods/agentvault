## 2024-06-27 - O(N*M) Rendering Bottlenecks
**Learning:** In the `agentvault-app` frontend, nested array iterations (`filter` and `reduce`) inside `.map()` render loops lead to O(N*M) computational complexity, significantly degrading performance with large activity datasets.
**Action:** Avoid calculating derived metrics inside render loops. Pre-calculate aggregations into HashMaps (`Map<string, number>`) using `useMemo` in a single O(N) pass, then access the pre-computed values during rendering.
