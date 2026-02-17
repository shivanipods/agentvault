## 2024-05-22 - Zombie Rate Limiting
**Vulnerability:** Rate limiting logic (`RateLimiter` struct) existed and was initialized in `AppState`, but the `check_limit` method was never called in any API handler, leaving the API completely unprotected against abuse.
**Learning:** The presence of security code (files, structs) does not imply active protection. Developers likely implemented the logic but forgot to wire it up to the request lifecycle.
**Prevention:** Enforce integration tests that specifically target security controls (e.g., sending excess requests to verify 429 responses) rather than just testing the logic unit in isolation.
