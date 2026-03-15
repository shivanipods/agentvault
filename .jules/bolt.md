
## 2024-03-15 - React O(N*M) Aggregation Pattern in Analytics
**Learning:** The UI aggregated activity logs via nested `.filter().reduce()` calls inside `.map()` loops. This created O(N*M) time complexity during render, causing extreme performance drops when rendering analytics with large activity logs.
**Action:** Replace nested loops by precomputing aggregation data (e.g. `totalSpending`, `serviceSpendings`, `agentSpendings`, and `maxSpending`) in a single O(M) pass using `useMemo` and object dictionaries. Use these lookups inside the `.map()` loops, remembering to guard against division by zero (e.g., `maxSpending > 0`).
