## 2024-06-27 - Implement Missing Rate Limiting
**Vulnerability:** Rate limiting was initialized in `AppState` but never actively enforced on API endpoints (`get_context`, `report_action`).
**Learning:** It is common for security mechanisms to be instantiated but accidentally omitted from route handlers during development.
**Prevention:** Ensure integration tests exist that specifically verify rate limits are hit by simulating excessive requests to protected endpoints.
