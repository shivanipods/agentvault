## 2024-05-24 - Rate Limiting on API Endpoints
**Vulnerability:** Missing rate limiting on sensitive API endpoints (`get_context` and `report_action`).
**Learning:** The rate limiter was initialized in application state but never invoked in the actual route handlers, leaving the API vulnerable to DoS.
**Prevention:** Always ensure middleware or in-memory limiters are explicitly called in the request path before executing expensive operations.
