## 2024-05-24 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API endpoints `/api/context/{service}` and `/api/actions/report` lacked rate limiting checks, although a rate limiter was initialized in the application state.
**Learning:** Initializing security components (like `RateLimiter`) does not automatically enforce them. Each sensitive endpoint must explicitly invoke the check. This is a DoS vulnerability.
**Prevention:** Whenever a security middleware or state component is introduced, verify its actual invocation across all exposed endpoints. Use middleware where possible to enforce checks globally instead of relying on manual inclusion in each route handler.
