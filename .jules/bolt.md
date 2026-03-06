## 2024-05-18 - [Fix O(N²) Performance Bottleneck in React Render]
**Learning:** The React frontend exhibited an O(N²) complexity bottleneck inside `AnalyticsView` where `.map()` functions contained redundant nested `filter()` and `reduce()` arrays to calculate spending metrics over `recent_activity`.
**Action:** When dealing with aggregated data, complex array aggregations must be precomputed using `useMemo` outside of `.map()` loops to map data into O(1) lookup dictionaries, avoiding O(N^2) complexity during render.
