## 2024-06-25 - Missing Rate Limit Enforcement
**Vulnerability:** Rate limiting was missing on sensitive endpoints (`get_context` and `report_action`), exposing them to DoS and brute-force attacks.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers or formally registered as middleware.
**Prevention:** Always verify that configured security middlewares or objects are explicitly invoked or attached to the route pipeline.
