## 2026-05-10 - Optimize AnalyticsView array aggregations
**Learning:** Nested array operations like `.filter().reduce()` inside `.map()` cause O(N*M) or worse complexity on every render.
**Action:** Use `useMemo` to precompute aggregates in a single O(N) pass to optimize UI performance.
