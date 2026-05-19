## 2026-05-19 - Missing Rate Limiting Enforcement
**Vulnerability:** The rate limiter initialization was present in `server.rs`, but it wasn't being enforced on the `/api/context/{service}` or `/api/actions/report` API endpoints.
**Learning:** State-initialized rate limiters in Actix-web handlers must be explicitly checked within individual route handlers before processing.
**Prevention:** Always verify that security middlewares or logic (like rate limiters) are actively invoked on critical or resource-heavy endpoints.
