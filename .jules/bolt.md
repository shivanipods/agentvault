## 2024-05-18 - Prevent O(N*M) complexity in React mapping
**Learning:** Nested array aggregations like `.filter().reduce()` inside `.map()` loops in React render methods cause severe performance degradation on large datasets.
**Action:** Precompute aggregated lookups in a single O(N) pass using `useMemo` before rendering mapped components.
