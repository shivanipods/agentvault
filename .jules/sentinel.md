## 2025-05-23 - Unused Rate Limiter
**Vulnerability:** Rate Limiter logic was implemented but not hooked up to API endpoints, leaving the API vulnerable to DoS.
**Learning:** Checking for the *existence* of security controls is insufficient; verification of their *application* is crucial.
**Prevention:** Use integration tests that specifically target the security control (e.g., provoke a rate limit) rather than just unit testing the control logic.
