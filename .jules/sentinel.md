## 2024-06-25 - Missing Rate Limit Check
**Vulnerability:** Rate limit missing on the `report_action` endpoint in `server.rs`.
**Learning:** Even if a rate limiter is initialized in state, each route handler must explicitly invoke `state.rate_limiter.check_limit(agent_id)` to enforce it before performing expensive operations like database writes.
**Prevention:** Establish a pattern where all API handlers utilizing the `X-Agent-Id` header explicitly perform the rate limit check as the first operation, or implement it as middleware for all authenticated routes.
