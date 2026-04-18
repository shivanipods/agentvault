## 2024-04-18 - Missing Explicit Rate Limit Invocation in Actix Handlers
**Vulnerability:** In-memory rate limiting was initialized in AppState but not enforced on endpoints like get_context and report_action.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter middleware or object in the AppState does not automatically enforce it on routes. It must be explicitly invoked (e.g., state.rate_limiter.check_limit()) within individual handlers or formally registered as middleware.
**Prevention:** Always explicitly call the rate limiter within route handlers before performing any database operations.
