## 2024-05-24 - Missing Rate Limit Enforcement in Actix Handlers
**Vulnerability:** Rate limiting was initialized in app state but never explicitly checked in sensitive API endpoints (`get_context`, `report_action`), leaving the app vulnerable to DoS attacks.
**Learning:** Actix-web state-based rate limiters are inert unless explicitly invoked within the route handlers themselves.
**Prevention:** Always verify that rate limiter middleware or state methods are actively called before performing resource-intensive operations or database queries.
