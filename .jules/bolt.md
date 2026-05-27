## 2024-05-15 - [O(N*M) Render Latency in Analytics Arrays]
**Learning:** Complex array aggregations (like nested .filter().reduce() inside .map() loops) inside React components run on every render, causing O(N*M) or worse time complexity which severely degrades UI performance as activity logs grow.
**Action:** Always extract array aggregations into a single O(N) pass using useMemo to create O(1) lookup maps before mapping over UI elements.
