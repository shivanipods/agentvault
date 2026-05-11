## 2025-02-14 - Fix Missing Rate Limiting and Uppercase Headers

**Vulnerability:** Missing rate limit enforcement and uppercase HTTP header names.
**Learning:** `state.rate_limiter` was initialized but never invoked on sensitive endpoints, exposing the API to DoS and brute force. Also, Actix expects header names parsed via `req.headers().get()` to be strictly lowercase (e.g. `x-agent-id`); uppercase strings can cause runtime failures.
**Prevention:** Always ensure `check_limit` is explicitly called inside the endpoint handler before processing data. Verify header queries strictly use lowercase string literals in Actix/http applications.
