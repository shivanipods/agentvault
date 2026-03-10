## 2024-05-18 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API endpoints `get_context` and `report_action` do not enforce rate limiting despite the `RateLimiter` being initialized and available in the app state.
**Learning:** Initializing a security component is not enough; it must be explicitly invoked in the handlers.
**Prevention:** Always verify that security middleware or checks are actively called in the request lifecycle.
