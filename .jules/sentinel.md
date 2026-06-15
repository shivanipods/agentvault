## 2026-06-15 - [CORS Misconfiguration]
**Vulnerability:** Permissive CORS configuration using `.allow_any_origin()` with credentials support enabled (`.supports_credentials()`).
**Learning:** Using `.allow_any_origin()` combined with credential support enables dangerous CSRF and cross-origin data leakage from arbitrary origins.
**Prevention:** Always explicitly whitelist known origin domains, even in local development or internal tools.
