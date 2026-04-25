## 2025-05-23 - Missing Rate Limiting on Agent Endpoints
**Vulnerability:** Missing rate limits on `get_context` and `report_action` endpoints allowed malicious or runaway agents to perform Denial of Service (DoS) attacks on the database by sending unlimited requests. The IDOR vulnerability in `upsert_agent` could also be abused more easily.
**Learning:** `upsert_agent` is unconditionally called in both endpoints to track agents, which modifies the database `agents` table and the `access_logs` table without any prior rate limit checking.
**Prevention:** Ensure the existing `RateLimiter` is explicitly invoked via `state.rate_limiter.check_limit(agent_id)` at the very beginning of request handlers, *before* any state modifications or database accesses.
