## 2026-04-24 - Missing Rate Limits
**Vulnerability:** Missing rate limit on sensitive endpoints (get_context, report_action).
**Learning:** The application instantiated a RateLimiter but failed to use it in the Actix route handlers before performing DB operations, enabling DoS attacks.
**Prevention:** Always ensure rate limit middleware or manual checks are explicitly invoked at the start of endpoint handlers.
