## 2024-05-18 - Optimize React Aggregations
**Learning:** Complex array aggregations (e.g., nested `.filter().reduce()` inside `.map()` loops) in React components like `AnalyticsView` cause O(N*M) or worse complexity on every render, leading to performance bottlenecks when the activity feed grows.
**Action:** Always use `useMemo` to precompute lookups and aggregate values in a single O(N) iteration instead of calculating them inside the render loop for list items.
