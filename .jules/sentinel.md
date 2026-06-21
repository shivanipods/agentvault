## 2024-05-20 - [Add Rate Limiting to API Endpoints]
**Vulnerability:** Missing rate limiting on sensitive `/api/context/{service}` and `/api/actions/report` endpoints allows potential brute-force or denial-of-service (DoS) attacks by malicious agents.
**Learning:** Rate limiting infrastructure was present (`RateLimiter` structure in `agentvault-app/src-tauri/src/api/rate_limiter.rs` and added to `AppState`) but wasn't actively checked in the request handlers.
**Prevention:** Always verify that configured security middleware and components (like rate limiters) are actively invoked within the core request handling logic.
