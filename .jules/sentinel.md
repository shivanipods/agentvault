## 2023-10-27 - Missing Rate Limit Enforcement in Actix Handlers
**Vulnerability:** The rate limiter was initialized in AppState but not actively checked within the `get_context` and `report_action` route handlers, leaving the API vulnerable to DoS and brute-force credential stuffing.
**Learning:** Actix-web state-initialized rate limiters are inert unless explicitly invoked via `state.rate_limiter.check_limit(agent_id)` before processing logic.
**Prevention:** Always explicitly call the rate limiter checking function in sensitive endpoints before executing database or third-party API operations.
