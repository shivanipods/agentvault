## 2024-06-06 - Missing rate limit enforcement on sensitive endpoints
**Vulnerability:** Rate limiting was instantiated but not actively checked on `get_context` and `report_action` endpoints, leading to a DoS risk.
**Learning:** Security controls like rate limiting must be explicitly invoked in the request path; simply instantiating them in the application state is insufficient.
**Prevention:** Ensure middleware or explicit checks are present on all sensitive routes, verifying them with tests that simulate high request volumes.
