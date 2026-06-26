## 2024-06-26 - Missing Rate Limiting Enforcement
**Vulnerability:** The API had a rate limiter initialized in state but never called `check_limit()` on sensitive endpoints (`get_context` and `report_action`).
**Learning:** Security middleware or utility classes are useless if they are not actively invoked in the request pipeline.
**Prevention:** Ensure that rate limiting logic is either enforced globally via middleware or explicitly called at the very beginning of every sensitive route handler.
