## 2025-06-03 - [O(n²) to O(n) rendering improvement]
**Learning:** Found an O(n²) loop in the `AnalyticsView` component mapping over `top_services`. For every service, it iterated again over all `top_services` and their `recent_activity` to find the `maxSpending`.
**Action:** Always pre-calculate aggregate values like maximums using `useMemo` outside of `.map()` loops to reduce rendering time from O(n²) to O(n).
