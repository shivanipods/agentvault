## 2024-05-18 - [Missing Rate Limiting Enforcement]
**Vulnerability:** Rate limits initialized in AppState were never enforced on the `get_context` and `report_action` endpoints.
**Learning:** State components initialized in Actix-web are inert unless explicitly invoked within the route handlers.
**Prevention:** Always verify that initialized security middleware or state objects are actually called inside the corresponding handlers before proceeding to database or resource-intensive operations.
