## 2024-05-22 - Unenforced Rate Limiting
**Vulnerability:** Rate limiting was initialized but not enforced on sensitive endpoints (`get_context`, `report_action`).
**Learning:** Initializing a middleware or utility (like `RateLimiter`) is not enough; it must be explicitly called in handlers or applied as middleware.
**Prevention:** Add integration tests that specifically target security controls (e.g., verifying 429 responses) to ensure they are active.
