## 2024-05-24 - Rate Limiting Added to Sensitive Endpoints
**Vulnerability:** Missing rate limiting on sensitive /api/context/{service} and /api/actions/report endpoints.
**Learning:** The rate limiter was initialized in AppState but was never actually called in the route handlers, leaving the API vulnerable to DoS attacks and brute-force attempts from malicious agents.
**Prevention:** Always verify that initialized security middleware or limiters are actively integrated into the request lifecycle/handlers.
