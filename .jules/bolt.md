## 2025-06-18 - Avoid O(N*M) calculation in render loop
**Learning:** Calculating aggregations using `.filter().reduce()` inside a `.map()` iteration over an array causes O(N*M) bottlenecks during React renders.
**Action:** Pre-calculate these aggregations into `Map` or hash maps using `useMemo` before rendering to turn O(N*M) lookups into O(N) rendering.
