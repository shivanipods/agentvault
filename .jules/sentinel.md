## 2024-05-24 - Missing Rate Limit Enforcement in Actix Handlers
**Vulnerability:** Rate limiting was initialized in AppState but `check_limit` was never explicitly called in `get_context` or `report_action` handlers, leaving endpoints vulnerable to DoS.
**Learning:** Actix-web handlers must explicitly invoke rate limiting middleware or functions from the shared state; simply initializing it is inert.
**Prevention:** Always verify that initialized security structures (like rate limiters) are actively invoked on the critical paths of sensitive routes.
