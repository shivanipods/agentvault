# Sentinel's Journal

## 2025-10-26 - Unenforced Rate Limiting
**Vulnerability:** The rate limiting logic (`RateLimiter`) was fully implemented and initialized in the application state, but the check (`check_limit`) was never called in the API endpoints.
**Learning:** Presence of security code does not guarantee its execution. Always verify that security controls are actively enforced in the request path.
**Prevention:** Use middleware or framework-level features (like Actix middleware) to enforce rate limiting globally or per-route, rather than relying on manual calls in handlers which can be forgotten. Added integration tests to verify enforcement.
