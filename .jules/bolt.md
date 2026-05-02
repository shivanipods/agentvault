## 2026-05-02 - AnalyticsView Rendering Bottleneck
**Learning:** Complex array aggregations (e.g., nested .filter().reduce() inside .map() loops) in React components like AnalyticsView cause O(N*M) or worse complexity on every render.
**Action:** Precompute these lookups in a single O(N) iteration using useMemo to optimize UI performance.
