## 2024-04-22 - Missing Rate Limiting on API Endpoints
**Vulnerability:** The `get_context` and `report_action` endpoints logged activity to the database using the untrusted `X-Agent-Id` header without enforcing rate limits, creating a DoS vulnerability targeted at the database.
**Learning:** In Actix handlers, rate limiting checks must be executed before any database operations like `upsert_agent` to prevent malicious agents from overwhelming the database with requests.
**Prevention:** Always implement explicit in-memory rate limiting keyed by client identifiers on all public-facing API endpoints before accessing shared resources.
