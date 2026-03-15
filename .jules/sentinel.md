## 2024-03-15 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API endpoints `get_context` and `report_action` in `server.rs` do not enforce rate limiting. The `AppState` contains a `RateLimiter` (`state.rate_limiter`), but it is never checked (`state.rate_limiter.check_limit(agent_id)`) before processing requests.
**Learning:** In Actix architectures, placing a rate limiter inside the application state doesn't automatically apply it to routes. It must be explicitly invoked within handlers or implemented as a middleware.
**Prevention:** Ensure that state-based rate limiters are explicitly checked in all relevant API handlers, typically returning a 429 Too Many Requests status if the limit is exceeded.
