## 2024-06-05 - Missing Rate Limiting on API Endpoints
**Vulnerability:** API endpoints `get_context` and `report_action` lack rate limiting checks, allowing unbounded requests per agent.
**Learning:** Rate limiter instance was initialized in state but not actively invoked in route handlers, relying entirely on agent self-regulation.
**Prevention:** Ensure all sensitive endpoints actively invoke initialized rate limiters (`state.rate_limiter.check_limit()`) before processing requests or database operations.
