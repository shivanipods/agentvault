## 2024-05-22 - Missing Rate Limiting
**Vulnerability:** API endpoints `get_context` and `report_action` were missing rate limiting logic, despite `RateLimiter` being initialized in `AppState`. This allowed unlimited requests from agents, potentially leading to DoS or credential brute-forcing.
**Learning:** Initializing a security control (like `RateLimiter`) in `AppState` is not enough; it must be explicitly invoked in route handlers. The codebase had the mechanism but failed to wire it up.
**Prevention:** Always verify security controls are actually *called* in the request path. Add integration tests that specifically attempt to bypass limits (e.g., send N+1 requests).
