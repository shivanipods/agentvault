## 2024-05-24 - Actix Middleware Rate Limiter Not Enforced
**Vulnerability:** Missing rate limiting on sensitive endpoints (`get_context`, `report_action`) despite a `RateLimiter` being initialized and passed in `AppState`.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers or formally registered as middleware.
**Prevention:** When implementing a rate limiter using `AppState`, ensure that every handler exposed to the public explicitly calls the `check_limit` function, and ensure tests verify 429 responses.
