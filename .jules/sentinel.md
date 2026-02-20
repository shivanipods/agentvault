## 2025-05-15 - Unenforced Security Features
**Vulnerability:** Rate limiting was fully implemented in `RateLimiter` and initialized in `AppState`, but the `check_limit` method was never called in the API handlers.
**Learning:** Having security infrastructure in the codebase does not mean it is active. Dead code analysis or integration tests are crucial to verify that security controls are actually enforced.
**Prevention:** Always write integration tests that specifically trigger the security control (e.g., exceed the rate limit) to ensure it is wired up correctly.
