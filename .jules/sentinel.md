## 2024-03-23 - Missing Rate Limiting in API Handlers
**Vulnerability:** The API endpoints `get_context` and `report_action` were missing rate limit enforcement, despite having an active `RateLimiter` configured in `AppState`.
**Learning:** In Actix-web, initializing a rate limiter in the application state does not automatically enforce it. It must be explicitly invoked within each relevant handler.
**Prevention:** Ensure that rate-limiting logic (e.g., `state.rate_limiter.check_limit()`) is actually called in endpoint handlers, or implemented as a formal middleware, rather than just instantiated.
