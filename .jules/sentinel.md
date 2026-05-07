## 2026-05-07 - Rate Limiter Bypass Prevention
**Vulnerability:** The application initialized a rate limiter but failed to explicitly call it within the `get_context` and `report_action` handlers, allowing agents to bypass rate limits and potentially execute DoS attacks.
**Learning:** In Actix-web applications, state-initialized rate limiters are inert unless explicitly checked within individual route handlers before processing. Additionally, using uppercase strings for headers in the `http` crate causes runtime panics.
**Prevention:** Always verify that rate limiting middleware or checks are actively invoked early in the handler function, and enforce strictly lowercase strings for header lookups in `http`.
