# Sentinel Journal

## 2024-03-22 - [Implemented but Unenforced Rate Limiting]
**Vulnerability:** The `RateLimiter` struct and initialization logic existed in `server.rs` and `AppState`, but the check was never called in the request handlers (`get_context`, `report_action`).
**Learning:** Existence of security code (like rate limiters) does not imply it is active. Always verify the "enforcement point".
**Prevention:** Integration tests that specifically target the security mechanism (e.g., sending many requests to trigger the limit) are necessary to prove it works.
