## 2024-05-15 - Missing Rate Limiting
**Vulnerability:** API endpoints lacked active rate limit checking before hitting the database, allowing potential DoS.
**Learning:** Initializing a rate limiter in state is inert without explicit checks in the handler logic.
**Prevention:** Always enforce rate limits at the beginning of API handlers before any DB access.
