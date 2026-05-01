## 2024-05-14 - Optimize AnalyticsView computations
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components like `AnalyticsView` cause O(N*M) or worse complexity on every render, severely degrading performance as data scales.
**Action:** Use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`, `totalSpending`) in a single O(N) iteration, optimizing UI performance by avoiding redundant calculations on each render.
