## 2024-04-04 - O(N*M) Complexity in React loops and division by zero
**Learning:** Complex array aggregations inside `.map()` loops, such as `.filter().reduce()`, can cause O(N*M) complexity. Additionally, using values like `maxSpending` derived from arrays in division operations can cause division by zero if not guarded.
**Action:** Use `useMemo` to precompute lookups (e.g., `serviceSpendings`, `agentSpendings`) outside of `.map()` loops. Always verify divisors are greater than zero before performing division in UI styling or logic.
