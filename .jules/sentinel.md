## 2025-03-03 - Enforced Agent Rate Limiting
**Vulnerability:** The API endpoints were exposed to DoS attacks because the rate limiting functionality was initialized in `AppState` but not actively enforced in the `get_context` or `report_action` endpoints.
**Learning:** Initializing security features like a rate limiter in the state is useless unless the check is explicitly invoked in each handler before processing requests or writing to the database.
**Prevention:** Always verify that security middleware or state-level checks are actively being called and enforced within the request lifecycle in Actix-web handlers.
