## 2024-05-22 - Missing Enforcement of Security Controls
**Vulnerability:** Rate limiting logic was implemented in `RateLimiter` struct but was never called in the request handlers (`get_context`, `report_action`), leaving the API vulnerable to DoS.
**Learning:** Having security code (like `RateLimiter`) does not mean it's being used. Always verify that security controls are hooked into the request lifecycle.
**Prevention:** Use middleware or a centralized request pipeline that enforces security controls (auth, rate limiting) by default, rather than relying on manual calls in each handler.
