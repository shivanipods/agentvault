## 2025-02-20 - React Array Processing Optimization
**Learning:** Complex array aggregations (like nested `.filter().reduce()` inside `.map()` loops) in React components cause severe performance degradation due to O(N*M) time complexity on every render, which becomes a bottleneck as the dataset grows.
**Action:** Always extract aggregations out of render loops and precompute them using `useMemo` to create O(1) lookup maps in a single O(N) iteration, significantly reducing the recalculation overhead.
