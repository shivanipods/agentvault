## 2024-06-26 - Pre-calculate Derived Metrics
**Learning:** Rendering loops that repeatedly map, filter, and reduce large arrays (like recent_activity) can cause O(N*M) bottlenecks and severely degrade React performance.
**Action:** Use `useMemo` to pre-calculate derived metrics into HashMaps (`Map<string, number>`) so that lookups inside render loops are O(1) operations. Ensure the hook is placed after the corresponding `useState` declarations.
