## 2024-05-15 - Precomputing aggregations in AnalyticsView

**Learning:** Complex array aggregations in React components (e.g., `AnalyticsView` in `App.tsx`) were using nested `.filter().reduce()` calls inside `.map()` loops, causing an O(N*M) time complexity during rendering, making the app slow.
**Action:** Always optimize by using `useMemo` to precompute lookups outside of `.map()` loops. Additionally, ensure the UI logic guards against division by zero when using these precomputed values (e.g., checking `maxSpending > 0`).