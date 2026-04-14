## 2024-05-24 - Precomputing Complex Aggregations using useMemo in React
**Learning:** Complex array aggregations inside .map() loops lead to O(N*M) complexity causing slow renders. Precomputing lookups using useMemo outside the loop prevents redundant calculations on every render.
**Action:** Use useMemo to aggregate and map data efficiently before rendering lists, avoiding division by zero in UI.
