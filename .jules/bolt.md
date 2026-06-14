## 2024-05-24 - Pre-calculate derived metrics to avoid O(N*M) render bottlenecks
**Learning:** Repeatedly filtering or reducing large arrays inside React `.map()` render loops creates severe performance bottlenecks.
**Action:** Pre-calculate derived metrics into HashMaps using `useMemo` to achieve O(N) linear time and avoid unnecessary re-computations during rendering.
