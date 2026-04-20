## 2026-04-20 - [Missing Rate Limiting Enforcement]
**Vulnerability:** Rate limiting object was initialized in AppState but never explicitly invoked in sensitive endpoints (get_context, report_action).
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the AppState does not automatically enforce it on routes. It must be explicitly invoked (e.g., state.rate_limiter.check_limit()) within individual handlers or formally registered as middleware.
**Prevention:** Always verify that rate limiting components are actively called or registered as middleware, especially before database operations to prevent DoS attacks.
