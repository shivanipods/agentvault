## 2025-02-14 - Pre-DB Rate Limiting for DoS Protection
**Vulnerability:** Missing rate limiting before database operations (IDOR/DoS via `upsert_agent` with untrusted `X-Agent-Id` and `X-Agent-Name` in Actix handlers).
**Learning:** In Actix web, rate limit checks must run before database operations to prevent database resource exhaustion from malicious actors spanning multiple identities or rapid requests.
**Prevention:** Always use `state.rate_limiter.check_limit(agent_id)` at the start of any endpoint performing database writes to validate limits before touching persistent storage.
