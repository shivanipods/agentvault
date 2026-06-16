## 2024-06-16 - Prevent O(N*M) Rendering Bottleneck in React
**Learning:** Using repeated array filtering and reduction inside map loops in React components can cause significant O(N*M) performance drops on large datasets.
**Action:** Pre-calculate aggregation metrics into a hash map via `useMemo` in a single O(N) pass to reuse values efficiently during render.
