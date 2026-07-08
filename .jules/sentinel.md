## 2026-07-08 - [Overly Permissive CORS Configuration]
**Vulnerability:** The API allowed any origin using `.allow_any_origin()` with `.supports_credentials()`, making it vulnerable to cross-origin attacks from malicious sites.
**Learning:** Local development sometimes requires dynamic ports for agents, leading developers to bypass CORS completely instead of validating the origin scheme and host.
**Prevention:** Use `.allowed_origin_fn` to explicitly whitelist safe local origin patterns (e.g., `http://localhost:`, `http://127.0.0.1:`, `tauri://localhost`) rather than using a wildcard.
