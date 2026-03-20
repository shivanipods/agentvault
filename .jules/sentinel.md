## 2024-05-18 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API handlers `get_context` and `report_action` were completely missing rate limiting checks despite the rate limiter being initialized in `AppState`. The methods could be spammed without consequence.
**Learning:** Initializing a rate limiter middleware or object in `AppState` does not automatically enforce it on routes in Actix unless it is explicitly invoked inside the handlers (e.g., `state.rate_limiter.check_limit()`) or formally registered as an Actix middleware (`.wrap()`).
**Prevention:** Always verify that rate limiters and auth checks are either globally applied as middleware or explicitly invoked at the start of every relevant handler. Do not assume existence in state means enforcement.
