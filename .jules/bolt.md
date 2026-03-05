## 2025-03-05 - Optimize O(n^2) aggregations in AnalyticsView
**Learning:** In `AnalyticsView` within `agentvault-app/src/App.tsx`, spending calculations for agents and services are performed inside `.map()` iterations, causing O(N^2) complexity where `maxSpending` computes aggregations for all services *for each service*.
**Action:** Use `useMemo` to precompute spending dictionaries mapping `agent_id -> spending` and `service -> spending`, ensuring O(N) traversal, then use these lookup maps in the render logic to maintain O(1) performance during component renders.
