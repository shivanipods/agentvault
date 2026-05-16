## 2026-05-16 - [Optimize AnalyticsView Array Aggregations]
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components cause O(N*M) or worse complexity on every render.
**Action:** Use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`) in a single O(N) iteration to optimize UI performance.
