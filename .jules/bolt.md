## 2024-07-03 - [Missing memoization causing O(N*M) calculation]
**Learning:** Found a case where O(N*M) calculation occurs during component rendering due to missing pre-computation via useMemo.
**Action:** Replace `reduce`/`filter` over the whole activity array within an inner loop over the agents/services by calculating `Map` objects once using `useMemo`.
