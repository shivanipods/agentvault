## 2024-05-18 - React O(N*M) Aggregation Optimization
**Learning:** Complex array aggregations (like nested `.filter().reduce()` inside `.map()` loops) in React components cause severe O(N*M) performance degradation on every render.
**Action:** Use `useMemo` to precompute lookups in a single O(N) iteration, drastically improving main thread performance.
