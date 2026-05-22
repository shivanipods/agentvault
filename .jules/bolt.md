## 2025-02-18 - Replacing In-Render Analytics Aggregations with useMemo
**Learning:** Inline `.filter().reduce()` loops inside of mapped sub-components (like agent list rows) cause repetitive O(N*M) calculation cycles on every React render loop. This drastically degrades performance as log activity scales up.
**Action:** Pre-calculate analytics aggregations (`totalSpending`, `agentSpendings`, etc) within a single O(N) `useMemo` pass keyed on the data source array, replacing all inline filters with direct O(1) key lookups during mapping.
