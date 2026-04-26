
## 2026-04-26 - O(N*M) Complexity in React Renders
**Learning:** Complex array aggregations in React components like `AnalyticsView` can cause O(N*M) rendering delays due to nested `.filter().reduce()` loops inside `.map()`.
**Action:** Precompute these values using `useMemo` and an O(N) single-pass iteration with hash maps to optimize rendering times, ensuring to guard against division by zero.
