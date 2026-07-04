## 2024-07-04 - [HIGH] Fix overly permissive CORS configuration
**Vulnerability:** The API allowed requests from any origin via `.allow_any_origin()`, potentially exposing sensitive local agent APIs to cross-origin attacks from malicious websites.
**Learning:** Hardcoding `.allow_any_origin()` for dynamic local port support creates unnecessary exposure.
**Prevention:** Use `.allowed_origin_fn` to explicitly whitelist local origins (`localhost`, `127.0.0.1`, `tauri://localhost`) rather than universally allowing any origin.
