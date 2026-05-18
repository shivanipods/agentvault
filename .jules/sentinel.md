## 2024-05-20 - Missing Rate Limiting on API endpoints
**Vulnerability:** Rate limiting was missing on sensitive API endpoints (`get_context` and `report_action`), leaving them vulnerable to DoS attacks.
**Learning:** The rate limiter initialized in the Actix `AppState` was inert because it was not explicitly invoked within the route handlers before processing.
**Prevention:** Always explicitly call `state.rate_limiter.check_limit(agent_id)` at the start of route handlers to enforce request quotas.
