## 2026-02-24 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API endpoints `get_context` and `report_action` were vulnerable to abuse because the configured `RateLimiter` was instantiated but never invoked in the request handlers.
**Learning:** Instantiating a security control (like a RateLimiter) in the application state is not enough; it must be explicitly called in the request lifecycle (middleware or handler). The disconnect between `state.rate_limiter` existence and its usage was a silent gap.
**Prevention:** Implement rate limiting as a middleware that wraps the entire application or specific scopes, rather than relying on manual calls in every handler. Alternatively, add integration tests that specifically probe for rate limit enforcement (sending N+1 requests).
