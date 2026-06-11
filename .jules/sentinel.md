## 2024-11-23 - Missing Rate Limiter Enforcement
**Vulnerability:** Rate limiting was initialized in the `start_server` function but the `check_limit` method was never actually called in the route handlers (`/api/context/{service}` and `/api/actions/report`).
**Learning:** Security controls can be instantiated in the application state but completely bypassed if not explicitly enforced at the request handling layer.
**Prevention:** Always verify that initialized security middleware or limiters are actually invoked in the request lifecycle or route handlers.
