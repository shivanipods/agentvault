
## 2024-05-24 - Precompute aggregations inside useMemo to avoid repeated O(N) calculations in loops
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components like `AnalyticsView` cause O(N*M) or worse complexity on every render; use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`) in a single O(N) iteration to optimize UI performance.
**Action:** When working on React components with complex nested calculations (especially with mapped lists inside data presentation), immediately isolate those nested calculations using `useMemo` hooks.
