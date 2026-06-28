## 2024-03-20 - Avoid O(N*M) array operations in render loop
**Learning:** The AnalyticsView component was calculating derived metrics (agent and service spending) by repeatedly filtering and reducing the large `recent_activity` array inside `.map()` render loops, creating an O(N*M) performance bottleneck that scaled poorly with activity volume.
**Action:** Pre-calculate these derived metrics into HashMaps (`Map<string, number>`) using a single `useMemo` pass over the activity array, enabling O(1) lookups during rendering.
