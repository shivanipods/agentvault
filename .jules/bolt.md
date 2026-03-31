## 2024-05-18 - Optimize nested array calculations
**Learning:** In AnalyticsView, array operations (`.filter().reduce()`) inside the component's `render` loop (specifically inside a `.map()`) caused `O(M * N)` or worse time complexity, resulting in lag during renders, especially when finding max values inside the loop.
**Action:** Use `useMemo` to pre-calculate aggregate data (like spending maps) beforehand to reduce time complexity to `O(N)` and replace the in-render `.filter().reduce()` loops. Always guard against division by zero with `maxSpending > 0`.
