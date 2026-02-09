## 2026-02-09 - Missing Rate Limiting Enforcement
**Vulnerability:** The `RateLimiter` was initialized in `AppState` but its `check_limit` method was never called in the request handlers (`get_context`, `report_action`), effectively disabling rate limiting.
**Learning:** Security controls can be instantiated but not integrated, creating a false sense of security. Code that looks "complete" (imports, initialization) can still be functionally broken if the control path is missing.
**Prevention:** Integrate security controls as middleware or use frameworks that enforce them declaratively. Ensure integration tests verify that limits are actually applied, not just that the limiter logic works in isolation.
