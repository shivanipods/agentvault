## 2024-05-18 - Missing Rate Limiting on API endpoints
**Vulnerability:** The API logic defined a `RateLimiter` struct in `agentvault-app/src-tauri/src/api/rate_limiter.rs` but it was not being utilized to enforce rate limiting inside `agentvault-app/src-tauri/src/api/server.rs`.
**Learning:** This missing check allows attackers or out-of-control agents to flood the `/api/context/{service}` and `/api/actions/report` endpoints, bypassing intended usage limits and potentially causing a Denial of Service (DoS).
**Prevention:** Always verify that security constructs (like rate limiters) configured in the state are actually invoked in the request pipeline before the request handler body executes.
