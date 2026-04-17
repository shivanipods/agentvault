## 2025-02-14 - Missing Rate Limits on API Endpoints
**Vulnerability:** Actix route handlers `get_context` and `report_action` were missing rate limit enforcement before performing operations.
**Learning:** In Actix, even if a rate limiter is added to `AppState`, it does not automatically enforce limits unless explicitly invoked (e.g. `state.rate_limiter.check_limit()`) in individual route handlers.
**Prevention:** Always verify that newly added endpoints explicitly call the rate limiter before performing actions, particularly before any database operations like `upsert_agent`.
