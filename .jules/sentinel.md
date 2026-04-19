## 2024-05-24 - Missing Rate Limiting on Actix Endpoints
**Vulnerability:** Actix route handlers (`get_context` and `report_action`) lacked rate limiting checks despite a `rate_limiter` being configured in the `AppState`.
**Learning:** Initializing a rate limiter object in the Actix `AppState` does not automatically apply it to all endpoints. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual route handlers.
**Prevention:** When adding new endpoints, ensure explicitly invoking rate limits before performing database interactions to prevent DoS attacks.
