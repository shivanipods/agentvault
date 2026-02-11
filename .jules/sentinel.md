## 2025-02-18 - Unimplemented Rate Limiter
**Vulnerability:** `RateLimiter` struct was fully implemented and initialized in `AppState` but never called in API handlers, leaving endpoints unprotected.
**Learning:** The presence of security code (structs, methods) can be misleading if integration is not verified. Developer likely forgot to hook it up.
**Prevention:** Always verify security controls with integration tests that attempt to bypass them (e.g. by sending excess requests). Use middleware patterns where possible to enforce controls globally rather than per-handler.
