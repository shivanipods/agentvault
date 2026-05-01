## 2024-05-24 - [Rate Limiting Enforcement]
**Vulnerability:** The rate limiter state was initialized and defined in `AppState`, but `check_limit` was not called in the API endpoints (`/api/context/{service}` or `/api/actions/report`), leading to missing rate limiting (High priority).
**Learning:** Initializing middleware or app state does not automatically enforce it on route handlers; it must be explicitly invoked within Actix-web handlers or applied as true Actix middleware if not handled manually.
**Prevention:** Ensure that all components added to AppState to enforce security policies are explicitly called or registered as middleware on endpoints.
