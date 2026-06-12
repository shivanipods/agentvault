## 2024-05-18 - Pre-calculating Derived Metrics in React
**Learning:** Computing aggregated metrics (like summing recent activity amounts) inside `.map` render loops for lists creates O(N*M) rendering bottlenecks and causes unnecessary recalculations.
**Action:** Use `useMemo` to pre-calculate derived metrics into HashMaps (`Map<string, number>`) before the render loop to optimize component performance.
