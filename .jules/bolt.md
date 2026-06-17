## 2024-05-24 - Pre-calculating derived metrics for render loops
**Learning:** Found O(N*M) recalculation inside React render loops where `filter` and `reduce` were used inside `.map()` arrays.
**Action:** Use `useMemo` to pre-calculate these aggregations into HashMaps (Map<string, number>) before the render loop, reducing time complexity from O(N*M) to O(N+M).
