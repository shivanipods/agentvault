## 2023-10-25 - O(N*M) Calculation Complexity in React Maps
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components like `AnalyticsView` cause O(N*M) or worse complexity on every render, severely impacting frontend performance for large arrays.
**Action:** Always use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`) in a single O(N) iteration instead of recalculating on render.
