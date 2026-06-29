## 2024-05-24 - Rate Limiting Added to Sensitive Endpoints
**Vulnerability:** Missing rate limiting on sensitive API endpoints (`/api/context/{service}` and `/api/actions/report`).
**Learning:** The rate limiter was initialized in state but not actively checked before processing requests.
**Prevention:** Always verify that rate limiters configured in the app state are explicitly invoked on routes that handle authentication context or write operations.
