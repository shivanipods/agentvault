## 2025-02-26 - O(N*M) bottlenecks in React map render loops
**Learning:** Calculating derived metrics (like aggregations or sums filtered by IDs) inside `.map()` render loops in React creates an O(N*M) performance bottleneck, as the inner filter/reduce operations are executed on the full dataset for every single item rendered.
**Action:** Pre-calculate all derived metrics into HashMaps (`Map<string, number>`) or consolidated objects using `useMemo` before returning JSX, allowing the `.map()` loops to use O(1) constant-time lookups instead.
