## 2025-02-24 - O(N*M) bottlenecks in render loops
**Learning:** React components containing `.map()` render loops that internally use `.filter()` and `.reduce()` on large state arrays can create severe O(N*M) performance bottlenecks on every render. This gets exponentially worse when calculating derived max values inside the loop.
**Action:** Always pre-calculate derived metrics and aggregations into HashMaps (Map<string, number>) using `useMemo` before rendering to reduce time complexity to O(N).
