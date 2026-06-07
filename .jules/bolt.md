## 2024-05-24 - O(N*M) Rendering Bottleneck with Nested Array Methods
**Learning:** Using chained array methods (like `.filter().reduce()`) inside a React `.map()` render loop recalculates everything on every render, causing an O(N*M) performance bottleneck that blocks the main thread on large datasets.
**Action:** Pre-calculate derived metrics into HashMaps (`Map<string, number>`) using `useMemo` outside the render loop, reducing the complexity to O(N+M) and preventing unnecessary recalculations.
