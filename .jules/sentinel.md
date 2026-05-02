## 2024-05-20 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The `/api/actions/report` and `/api/context/{service}` endpoints were vulnerable to DoS.
**Learning:** The Actix `AppState` initialized a `RateLimiter` but it was inert because route handlers failed to explicitly call `state.rate_limiter.check_limit(agent_id)` before processing.
**Prevention:** Always verify that initialized rate limiters or security middlewares are actively applied or invoked within the individual route handlers, particularly before performing heavy operations like database inserts or external CLI calls.
