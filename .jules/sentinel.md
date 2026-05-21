## 2026-05-21 - Missing Rate Limiter Enforcement
**Vulnerability:** State-initialized rate limiters were inert because they were not explicitly checked within individual route handlers, exposing endpoints to DoS attacks.
**Learning:** In Actix-web, rate limiters configured in AppState do not automatically apply to all routes unless explicitly invoked or implemented as a middleware.
**Prevention:** Explicitly invoke the rate limiter in sensitive route handlers before any database or heavy operations, or implement it as an Actix middleware applied to the entire application scope.
