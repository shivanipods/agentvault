## 2026-04-03 - Missing Rate Limiting Enforcement in Actix Handlers
**Vulnerability:** Rate limiting was configured in `AppState` but not explicitly enforced in sensitive endpoints like `/api/context/{service}` and `/api/actions/report`, allowing potential DoS attacks.
**Learning:** Initializing a rate limiter middleware or object in `AppState` does not automatically enforce it on routes in this Actix architecture.
**Prevention:** Always explicitly invoke `state.rate_limiter.check_limit()` within individual handlers or formally register it as an Actix middleware.
