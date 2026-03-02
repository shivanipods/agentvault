## 2024-03-02 - Missing Rate Limiting Enforcement
**Vulnerability:** The API server had a `RateLimiter` component configured and available in `AppState`, but it was never actually checked in the `get_context` and `report_action` endpoints. This meant agents could bypass the 100 requests/min and 1000 requests/hour limits, leading to potential DDoS and logging spam vulnerabilities.
**Learning:** Having a security component defined in configuration is insufficient if it is not explicitly enforced in every applicable handler route.
**Prevention:** Always verify that security middlewares or checks are explicitly called in the execution path of the endpoints they are meant to protect.
