## 2024-05-24 - Missing Rate Limiting on Sensitive API Endpoints
**Vulnerability:** Missing rate limiting on `get_context` and `report_action` endpoints.
**Learning:** Even if a rate limiter is instantiated and passed via state (`state.rate_limiter`), it must be explicitly called inside handlers. Missing this check allows an attacker to flood the endpoints, bypassing intended usage limits and potentially causing DoS or abuse.
**Prevention:** Ensure that all sensitive endpoints explicitly invoke the rate limiter check, e.g. `state.rate_limiter.check_limit(agent_id)`, and handle the limit exceeded error by returning a `429 Too Many Requests` status before proceeding with the core logic.
