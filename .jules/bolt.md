## 2025-06-19 - Pre-calculating derived UI metrics
**Learning:** Rendering maps in React with internal Array.filter and Array.reduce operations causes extreme O(N*M) or O(N^2) bottlenecks when rendering complex list UI such as Analytics graphs.
**Action:** Use `useMemo` to pre-calculate all derived metrics into HashMaps (`Map<string, number>`) so that the render mapping only performs an O(1) loop up.
