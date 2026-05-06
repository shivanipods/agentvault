## 2024-05-15 - React Array Aggregations Render Loop Complexity
**Learning:** Complex array aggregations (like nested `.filter().reduce()`) inside React `.map()` loop renders cause severe performance issues (O(N*M) or worse time complexity).
**Action:** Always precalculate lookups (e.g., using a single O(N) iteration into a `Record<string, number>`) and memoize them with `useMemo` so that lookups inside `.map()` loops during render are O(1) time complexity.
