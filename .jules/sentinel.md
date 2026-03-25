## 2024-05-18 - Missing Rate Limiting in Sensitive Endpoints
**Vulnerability:** The `get_context` and `report_action` endpoints in `server.rs` do not enforce the rate limiter initialized in the `AppState`.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers or formally registered as middleware.
**Prevention:** Always ensure that when a rate limiter is added to the application state, it is explicitly called in the corresponding handlers, or utilize an Actix middleware to enforce it globally.
