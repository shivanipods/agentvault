## 2024-05-24 - Missing Rate Limiting on Actix Endpoints
**Vulnerability:** The sensitive `get_context` and `report_action` endpoints lacked rate limiting, allowing unrestricted API access which could lead to DoS attacks.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers or formally registered as middleware.
**Prevention:** Always verify that rate limiters defined in application state are explicitly called within endpoint handlers, especially for sensitive routes.
