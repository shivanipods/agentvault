## 2025-02-12 - Rate Limiting Gap
**Vulnerability:** Rate limiting was initialized in the application state but not enforced in API handlers.
**Learning:** Initializing security controls (like `RateLimiter`) in `AppState` is insufficient; they must be explicitly called in middleware or handlers. Code review can miss this if only looking at initialization.
**Prevention:** Use middleware for cross-cutting security concerns like rate limiting to ensure it applies to all routes by default, rather than relying on manual calls in each handler.
