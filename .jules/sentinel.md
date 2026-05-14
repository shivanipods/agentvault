## 2026-05-14 - Missing Rate Limiter Enforcement
**Vulnerability:** Rate limiting was not enforced on sensitive endpoints.
**Learning:** In Actix-web, state-initialized rate limiters are inert unless explicitly checked within individual route handlers before processing.
**Prevention:** Always invoke rate limiter checks (e.g., `state.rate_limiter.check_limit`) directly in route handlers before any database or sensitive operations.
