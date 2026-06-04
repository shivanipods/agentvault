## 2024-05-24 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The sensitive API endpoints (`get_context` and `report_action`) were missing rate limiting checks.
**Learning:** Rate limiting logic was instantiated in the application state but not actively enforced at the route handler level, allowing potential DoS attacks.
**Prevention:** Explicitly invoke rate limiter checks on all sensitive handlers before performing state modifications or database access.
