## 2026-04-29 - Missing Rate Limit Enforcement
**Vulnerability:** API endpoints `get_context` and `report_action` were vulnerable to DoS attacks because rate limits were initialized but never checked.
**Learning:** State-initialized rate limiters in Actix are inert unless explicitly invoked within the route handlers before processing.
**Prevention:** Always verify that initialized security middleware or state objects are actually called in the request lifecycle.
