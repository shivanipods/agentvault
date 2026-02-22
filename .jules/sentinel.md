## 2025-05-24 - Missing Rate Limiting on Sensitive Endpoints
**Vulnerability:** The API endpoints `get_context` and `report_action` were vulnerable to abuse because they lacked rate limiting enforcement, despite a `RateLimiter` being initialized in the application state.
**Learning:** Initializing a security control (like `RateLimiter`) is not enough; it must be explicitly invoked in the request handling path. The gap existed because the rate limiter was added to the state but never called in the handlers.
**Prevention:** Always verify security controls with integration tests that specifically attempt to bypass them (e.g., sending requests faster than the limit allows). Automated regression tests for security features are essential.
