## 2024-05-24 - Missing Rate Limiting Checks
**Vulnerability:** Rate limiting was initialized in AppState but never actually checked in the API handlers before processing requests and database operations.
**Learning:** Initializing a security control (like a RateLimiter) in state is insufficient if the enforcement logic (`check_limit`) is not explicitly invoked in the request pipeline.
**Prevention:** Always verify that security middlewares or state-bound controls are actively called and their results enforced within the route handlers, not just initialized.
