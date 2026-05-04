
## 2026-05-04 - Rate Limiter Unenforced
**Vulnerability:** The rate limiter was initialized in AppState but not actually enforced in route handlers (like get_context and report_action).
**Learning:** In Actix-web, state-initialized rate limiters are inert unless explicitly checked within individual route handlers before processing.
**Prevention:** Always verify that rate limit middleware or state checks are actively invoked in sensitive routes, rather than just being initialized.
