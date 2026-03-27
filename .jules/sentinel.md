## 2024-05-24 - Rate limiting missing in Actix routes
**Vulnerability:** The rate limiter was initialized in `AppState` but `check_limit` was never called inside the route handlers (`get_context`, `report_action`), leaving the API open to DoS.
**Learning:** In Actix, initializing a rate limiter in the app state doesn't automatically apply it. It must be explicitly invoked in the handlers or added as middleware.
**Prevention:** Always verify that newly implemented security components (like rate limiters) are actually invoked in the request lifecycle.
