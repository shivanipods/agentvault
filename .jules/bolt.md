## 2024-05-15 - React O(N*M) Render Aggregation
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components like `AnalyticsView` cause O(N*M) or worse complexity on every render, severely impacting frontend performance when tracking agent activity history.
**Action:** Use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`, and maximums) in a single O(N) iteration, changing nested render lookups to O(1) property access.
