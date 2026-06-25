## 2024-05-15 - React Render Bottlenecks
**Learning:** Using `.filter()` and `.reduce()` inside `.map()` render loops for arrays causes O(N*M) algorithmic bottlenecks on every re-render.
**Action:** Always pre-calculate derived array aggregations using O(N) HashMaps (`Map<string, number>`) inside a `useMemo` hook prior to rendering the components.
