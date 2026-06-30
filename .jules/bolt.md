## 2026-06-30 - [Pre-calculating Analytics metrics]
**Learning:** In the agentvault-app frontend, redundantly filtering the `recent_activity` array inside `.map()` loops over `active_agents` and `top_services` creates a severe O(N*M) performance bottleneck in `AnalyticsView`.
**Action:** Always pre-calculate derived metrics like spending aggregations into HashMaps using `useMemo` in a single pass before rendering, rather than processing them inline.
