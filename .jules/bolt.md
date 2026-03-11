## 2024-05-15 - [Analytics Rendering Performance Optimization]
**Learning:** React components containing multiple map iterations over unmemoized nested filtering can create an unexpected processing bottleneck. In `AnalyticsView`, filtering `recent_activity` to find each agent's and service's total spending inside multiple map calls created an O(n*m) rendering cost each time the component re-rendered.
**Action:** Lift complex data reduction into a `useMemo` block that calculates summary metrics simultaneously.
