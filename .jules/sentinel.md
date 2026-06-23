## 2024-05-28 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The API had a RateLimiter implemented and added to the application state, but the limits were never actually checked in the endpoint handlers (`get_context`, `report_action`), leaving the API vulnerable to DoS.
**Learning:** Security controls must be actively enforced at the boundaries (endpoints/middleware), not just instantiated in the application state. Dead code can create a false sense of security.
**Prevention:** Always verify that security middleware or checks are actively invoked in the request lifecycle and write tests that specifically verify rate limit blocking behavior.
