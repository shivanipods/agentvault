## 2026-04-26 - Rate Limiter Integration
**Vulnerability:** Missing rate limit enforcement on sensitive agent-facing endpoints (get_context, report_action) despite initialization.
**Learning:** In Actix-web, state initialized rate limiters are inert unless explicitly checked within individual route handlers before processing.
**Prevention:** Always verify that initialized rate limiters are actively invoked in all relevant handlers and return appropriate 429 Too Many Requests responses.
