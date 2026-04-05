## 2025-05-15 - Rate Limiting Must Be Explicitly Invoked
**Vulnerability:** The 'RateLimiter' was instantiated in 'AppState' but not actually invoked in the sensitive API handlers like 'get_context' and 'report_action'.
**Learning:** In Actix architectures in this codebase, initializing a rate limiter middleware or object in 'AppState' does not automatically enforce it on routes. It must be explicitly invoked within individual handlers.
**Prevention:** Always verify that security mechanisms (like rate limiters) are not just initialized but actively called and their results evaluated in the request lifecycle.
