## 2026-04-30 - Optimize complex aggregations in React loops
**Learning:** In React components like AnalyticsView, nesting complex array aggregations (like `.filter().reduce()`) inside `.map()` iterations leads to O(N*M) or worse render complexity. This blocks the main thread and severely impacts UI responsiveness as the recent_activity data grows.
**Action:** Use `useMemo` to precompute lookup maps (e.g., `serviceSpendings`, `agentSpendings`) with a single O(N) iteration over the large data source, converting the render-time complexity back to O(N).
