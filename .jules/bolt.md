## 2024-05-18 - Avoid O(N*M) map render bottleneck
**Learning:** Performing nested array filtering and reduction inside a component's `.map()` render loop leads to an O(N*M) rendering bottleneck.
**Action:** Pre-calculate aggregations into HashMaps (Map<string, number>) at the top level of the component using useMemo to eliminate repeated heavy work during renders.
