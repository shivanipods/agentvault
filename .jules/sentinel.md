## 2025-02-17 - Missing Rate Limiter Enforcement
**Vulnerability:** The RateLimiter was initialized in AppState and attached to the Actix HttpServer, but the actual limit checks (`check_limit`) were never explicitly called in the route handlers. This bypasses rate limiting entirely, opening up the system to DoS attacks.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers or formally registered as middleware.
**Prevention:** Always verify that security middleware/components are actually applied and invoked in the request lifecycle, rather than just being instantiated and passed to state.
