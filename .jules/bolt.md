## 2026-05-18 - Precomputing Complex Aggregations in Render
**Learning:** Nested array methods like `.filter().reduce()` inside `.map()` iterations create O(N*M) complexity on every render loop, severely impacting React performance when dataset grows.
**Action:** Always precompute these aggregations in a single O(N) iteration using `useMemo` and generate lookup maps (`Record<string, number>`) before rendering components.
