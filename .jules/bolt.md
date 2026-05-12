## 2024-05-12 - O(N*M) Aggregation Bottleneck in React Render

**Learning:** I discovered a significant performance bottleneck in `AnalyticsView` where multiple nested array aggregations (`.filter().reduce()`) were placed inside `.map()` loops directly in the render function. This causes O(N*M) or worse complexity on every single render, which can severely lag the UI as the `recent_activity` list grows.
**Action:** Used `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`, and `totalSpending`) in a single O(N) iteration, reducing complexity to O(1) for the lookups inside the map loop, optimizing UI performance and preventing unnecessary re-calculations on every render.
