## 2026-04-11 - React Array Aggregation Optimization
**Learning:** Computing complex array aggregations like nested `.filter().reduce()` inside `.map()` loops causes O(N*M) complexity and unnecessary re-renders. In React components, precomputing lookup maps with `useMemo` outside the loop avoids performance bottlenecks.
**Action:** Always extract aggregations into `useMemo` to create precomputed O(1) hash map lookups when displaying related lists.
