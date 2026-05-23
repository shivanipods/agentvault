## 2024-05-18 - [Optimize AnalyticsView spend calculation]
**Learning:** React re-renders can be highly inefficient if multiple nested array operations `.filter().reduce()` are executed on every render. In `AnalyticsView`, `agentSpending` and `serviceSpending` aggregations repeat calculations for the same arrays in nested `.map()`.
**Action:** Use `useMemo` to compute and cache these map/dict structures once during component load, transforming O(N*M) lookups inside `.map()` into O(1) dictionary lookups or a single O(N) pass.
