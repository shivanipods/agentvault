## 2025-02-14 - [Actix Rate Limiter Missing Invocation]
**Vulnerability:** The `RateLimiter` initialized in the `AppState` was not being actively enforced in sensitive API handlers (`get_context`, `report_action`). This allowed infinite requests from the same agent, presenting a clear DoS vulnerability.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers.
**Prevention:** Always ensure that when a rate limiter is added to the application state, it is explicitly called in the handler logic (or registered as formal actix middleware) before processing the request.
