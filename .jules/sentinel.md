## 2025-01-20 - Actix Rate Limiter Middleware Bypass
**Vulnerability:** In-memory rate limiting was correctly initialized in the Actix `AppState` but was missing explicit invocation within route handlers (`get_context` and `report_action`), allowing malicious agents to bypass rate limits and potentially execute a DoS attack.
**Learning:** Initializing a rate limiter or middleware in Actix state does not automatically enforce it on routes unless it is either formally registered as an Actix middleware or explicitly called within each handler.
**Prevention:** Always verify that rate limiters and authentication checks are explicitly invoked in the handler body (e.g. `state.rate_limiter.check_limit()`) or globally applied via `.wrap()`.
