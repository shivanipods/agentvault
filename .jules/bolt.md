## 2024-06-04 - O(N^2) Analytics Loop in Render
**Learning:** Performing O(N*M) array iterations inside a React render function specifically for the analytics dashboard causes severe performance bottlenecks as data scales, as the same max spending value is recalculated multiple times per render pass.
**Action:** Always pre-calculate derived analytical values (e.g. max values, aggregated maps) in a single O(N) pass using \`useMemo\` to prevent expensive recalculations during re-renders.
