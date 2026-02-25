# Sentinel's Journal

## 2025-02-23 - Unused Security Scaffolding
**Vulnerability:** The rate limiting mechanism was fully implemented in `RateLimiter` and added to `AppState`, but completely unused in API handlers.
**Learning:** It existed because the developer likely scaffolded the `AppState` with good intentions but forgot to add the enforcement logic in the actual route handlers.
**Prevention:** Use middleware for cross-cutting concerns like rate limiting instead of manual checks in each handler to ensure consistent application.
