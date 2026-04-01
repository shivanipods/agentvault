## 2024-05-18 - Missing Rate Limiting on Sensitive Endpoints
**Vulnerability:** The API endpoints `get_context` and `report_action` extracted the `X-Agent-Id` but failed to call `state.rate_limiter.check_limit(agent_id)`, allowing unlimited requests.
**Learning:** In this Actix architecture, adding a `rate_limiter` to `AppState` does not automatically enforce it on endpoints; it must be explicitly invoked inside the handler functions or via middleware.
**Prevention:** Always verify that rate limiters and similar security checks initialized in the state are actually called within the route handlers, especially for sensitive operations.
