## 2024-05-24 - Unnecessary O(N*M) derived metric calculation in render
**Learning:** Computing derived aggregations (like spending per agent or per service) directly inside array `.map()` render loops creates an O(N*M) bottleneck, especially when N (agents/services) and M (activity logs) grow large. This is an anti-pattern.
**Action:** Use `useMemo` to pre-calculate these derived aggregations into a lookup map (`Map<string, number>`) *once* per render instead of recalculating them for every item in the list.
