## 2026-07-01 - [Pre-calculate Analytics Metrics]
**Learning:** The `agentvault-app` frontend performs multiple O(N*M) operations inside `.map()` rendering loops within the `AnalyticsView` component to calculate spending per agent and service, leading to unnecessary re-evaluations on every render.
**Action:** Use `useMemo` to pre-calculate derived metrics (total spending, agent spending map, service spending map) into HashMaps to eliminate O(N*M) rendering bottlenecks and ensure subsequent calculations query the constructed HashMaps.
