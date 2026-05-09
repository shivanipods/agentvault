## 2025-02-23 - [O(N*M) to O(N) React Loop Aggregation]
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) inside React components cause O(N*M) or worse complexity on every render, especially when tracking analytics data.
**Action:** Use `useMemo` to precompute aggregate lookups in a single O(N) iteration instead of calculating them inside mapping operations.
