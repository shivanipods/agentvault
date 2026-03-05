## 2024-05-24 - Missing Rate Limiting Enforcement on API Endpoints
**Vulnerability:** Rate limiting object was initialized and placed into application state but never checked in the actual handlers (`get_context`, `report_action`), allowing unbounded API requests and leaving the system open to abuse and denial of service.
**Learning:** Having rate-limiting middleware or state does not automatically protect endpoints. If a manual check is required (e.g., `state.rate_limiter.check_limit()`), it must be explicitly called in every sensitive handler.
**Prevention:** Review sensitive handlers (like token retrieval, reporting actions) to ensure defensive measures stored in state are actively engaged before fulfilling requests.
