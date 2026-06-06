## 2024-06-06 - Pre-calculate derived metrics
**Learning:** Re-calculating aggregations (like filtering/reducing) inside map render loops causes O(N*M) rendering bottlenecks in React components.
**Action:** Pre-calculate derived metrics into HashMaps using useMemo before rendering loops.
