## 2024-05-24 - Rate Limit Check Missing Before Database Access
**Vulnerability:** Rate limiter is initialized in AppState but not invoked in `get_context` or `report_action` before expensive database actions (`upsert_agent`).
**Learning:** State-initialized rate limiters are inert unless explicitly checked within individual route handlers. This allowed an unauthenticated/unlimited DoS attack targeting the database.
**Prevention:** Ensure rate limits are explicitly enforced before any database operations or intensive task inside the route handlers.
