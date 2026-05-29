## 2024-05-29 - Prevent Rate Limiting Bypass in API Handlers
**Vulnerability:** Rate limiters were initialized in app state but not explicitly checked within individual route handlers before processing, allowing DoS or log flooding attacks.
**Learning:** In Actix-web, rate limiting logic defined in state is inert unless explicitly invoked within the route handler logic.
**Prevention:** Always enforce rate limiting explicitly at the start of route handlers using `state.rate_limiter.check_limit()`.
