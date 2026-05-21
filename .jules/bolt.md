## 2024-05-24 - Initial setup
**Learning:** Initialized Bolt journal.
**Action:** Tracking performance bottlenecks in agentvault-app.
## 2026-05-21 - Optimize nested array aggregations in React render
**Learning:** In AnalyticsView, nested `.filter().reduce()` operations inside `.map()` loops caused O(N*M) or worse complexity on every render.
**Action:** Use `useMemo` to precompute lookup maps in a single O(N) iteration to optimize UI performance and avoid redundant aggregations.
