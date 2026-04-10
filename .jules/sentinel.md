## 2024-05-24 - Missing Rate Limit Check on Unauthenticated DB Endpoints
**Vulnerability:** Unauthenticated API endpoints `get_context` and `report_action` were performing a database write (`upsert_agent`) before checking the rate limit. This allowed an attacker to bypass rate limiting and spam the database with junk records, leading to a Denial of Service (DoS) condition via an uncontrolled `X-Agent-Id` header (IDOR).
**Learning:** Even if a rate limiter is initialized in the state, it must be explicitly invoked *before* any database or state modification logic in the route handler.
**Prevention:** Always place explicit rate limiter checks at the very beginning of route handlers that perform writes, and ensure they return `429 Too Many Requests` early before executing costly operations.
