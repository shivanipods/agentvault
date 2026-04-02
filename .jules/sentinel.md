## 2025-02-12 - Missing Actix Rate Limiter Execution
**Vulnerability:** API endpoints were vulnerable to DoS because the rate limiter in AppState was never explicitly checked within the handlers.
**Learning:** In Actix, initializing a rate limiter in state doesn't automatically enforce it; handlers must explicitly call the limit check or use middleware.
**Prevention:** Always verify that initialized security controls (like rate limiters) are actively invoked on all exposed endpoints.
