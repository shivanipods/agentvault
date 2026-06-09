## 2024-05-15 - React Render Bottleneck
**Learning:** O(N*M) nested `.filter().reduce()` operations inside `.map()` rendering loops can cause significant frontend performance issues when processing analytics activity.
**Action:** Always pre-calculate aggregated data using `useMemo` into HashMaps for O(1) lookups before the render loop.
