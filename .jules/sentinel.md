## 2025-05-15 - Actix Rate Limiting Enforcement
**Vulnerability:** The rate limiter configured in `AppState` was not being explicitly enforced on critical routes (e.g., `/api/context/{service}`, `/api/actions/report`), leading to potential DoS vulnerabilities by malicious or misbehaving agents.
**Learning:** In Actix architectures within this codebase, initializing a rate limiter object in the `AppState` does not automatically enforce it on routes. It must be explicitly invoked (e.g., `state.rate_limiter.check_limit()`) within individual handlers before any database or heavy operations.
**Prevention:** Always verify that newly added endpoints explicitly call the rate limiter middleware or logic if they involve database access or external APIs.
