## 2024-05-24 - O(N*M) complexity in React renders

**Learning:** Nested array aggregations (`.filter().reduce()`) inside `.map()` loops during React renders trigger massive performance bottlenecks (O(N*M) or worse) on every single render.
**Action:** Pre-calculate these aggregations using a single `useMemo` block that constructs O(1) lookup maps (e.g., `Record<string, number>`), bringing overall complexity down to O(N) before returning JSX.
