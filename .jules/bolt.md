## 2024-03-XX - O(N*M) Render Loop Bottlenecks
**Learning:** React components containing `.map()` loops that filter and reduce over large arrays (like `analytics.recent_activity`) on every render cause severe O(N*M) performance bottlenecks.
**Action:** Always pre-calculate derived metrics (like spending or activity aggregations) into HashMaps using `useMemo` before the render block. Ensure memoized logic queries the newly constructed HashMaps instead of redundantly re-filtering arrays.
