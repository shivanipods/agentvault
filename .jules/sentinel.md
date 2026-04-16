
## 2024-10-24 - Rate limit enforcement missing on API handlers
**Vulnerability:** Rate limiting was configured in `AppState` but not explicitly enforced in sensitive endpoints like `get_context` and `report_action` before expensive database operations (`upsert_agent`).
**Learning:** In Actix web setups within this repository, setting up a rate limiter struct in state does not automatically register it as global middleware. It must be explicitly invoked manually. If not invoked before DB operations, it leaves the database vulnerable to DoS.
**Prevention:** Always ensure new API endpoints explicitly call `state.rate_limiter.check_limit(agent_id)` *before* any state mutation or database reads/writes.
