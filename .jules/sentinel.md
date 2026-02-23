## 2025-02-18 - Missing Rate Limiting Enforcement
**Vulnerability:** Rate limiting logic existed in `RateLimiter` but was not called in API handlers.
**Learning:** Middleware or extraction logic (like `AppState`) doesn't automatically enforce constraints; explicit checks are needed in handlers or middleware.
**Prevention:** Use a middleware for rate limiting to ensure it's applied to all relevant routes automatically, or add integration tests that specifically test the enforcement.
