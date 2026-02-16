## 2025-05-18 - Unenforced Rate Limiting
**Vulnerability:** The `RateLimiter` struct was initialized and passed to `AppState`, but its `check_limit` method was never called in any request handlers.
**Learning:** Having security infrastructure code (like `rate_limiter.rs`) present does not guarantee it is active. Always verify the call sites.
**Prevention:** Use integration tests that explicitly attempt to exceed limits to verify enforcement, not just unit tests of the limiter logic itself.

## 2025-05-18 - Missing Content Security Policy
**Vulnerability:** `tauri.conf.json` explicitly sets `"csp": null`, disabling all Content Security Policy protections.
**Learning:** Default templates or dev configurations might disable CSP for convenience and be forgotten.
**Prevention:** Use a linter or CI check to flag `"csp": null` in `tauri.conf.json` before release.
