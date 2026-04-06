## 2026-04-06 - Precompute analytics aggregations
**Learning:** Complex array aggregations inside render loops in React, especially nested ones like in AnalyticsView, cause O(N*M) complexity leading to performance bottlenecks.
**Action:** Use useMemo to precompute lookups outside of .map() loops to optimize rendering performance, taking care to handle division by zero issues.
