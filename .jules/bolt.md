## 2024-06-23 - O(N*M) Rendering Bottlenecks in Data Visualizations
**Learning:** Found an extreme O(K^2 * M) rendering bottleneck inside `AnalyticsView` where `maxSpending` was calculated inside the `.map()` loop of `top_services`. Every service loop recalculated the total spending for ALL other services by iterating over the entire logs array, crippling performance on large datasets.
**Action:** Always pre-calculate aggregated datasets (like spending maps and max limits) using `useMemo` before rendering loops instead of running `.filter().reduce()` inside `.map()`.
