## 2026-05-17 - [O(N) Precomputation in React Renders]
**Learning:** Complex array aggregations (e.g., nested .filter().reduce() inside .map() loops) in React components like AnalyticsView cause O(N*M) or worse complexity on every render.
**Action:** Use useMemo to precompute lookups (e.g., serviceSpendings, agentSpendings) in a single O(N) iteration to optimize UI performance.
