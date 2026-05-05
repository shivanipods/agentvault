## 2024-05-24 - Initial Bolt Context\n**Learning:** Creating initial journal for Bolt to track performance optimizations in this repository.\n**Action:** Will read from this journal before future changes and record ONLY critical insights.

## 2026-05-05 - Optimize complex React aggregations
**Learning:** Complex array aggregations (e.g., nested .filter().reduce() inside .map() loops) in React components like AnalyticsView cause O(N*M) or worse complexity on every render.
**Action:** Use useMemo to precompute lookups (e.g., serviceSpendings, agentSpendings) in a single O(N) iteration to optimize UI performance.
