## 2025-03-07 - React Component Rendering Bottleneck
**Learning:** Performing multiple `.filter().reduce()` operations inside a `.map()` block in React components leads to an $O(N^2)$ algorithm being run on every render pass. For instance, calculating per-agent spending by filtering a large activity list inside the agent loop is extremely inefficient.
**Action:** When a component has complex array aggregations across lists, extract the logic into a `useMemo` block to parse the lists once, generating $O(1)$ lookup maps and caching the results to prevent unnecessary computation during renders.
