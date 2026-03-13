## 2024-03-13 - [Frontend Rendering Performance]
**Learning:** Found complex array aggregations inside React `.map()` loops inside the `AnalyticsView` component. Repeated array iterations inside a render loop scales O(n*m) where n is items and m is items.
**Action:** Use `useMemo` to precompute lookups outside of `.map()` loops.
