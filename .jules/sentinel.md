## 2025-03-09 - Overly Permissive CORS Configuration
**Vulnerability:** The API server used `Cors::default().allow_any_origin()` alongside `.supports_credentials()`.
**Learning:** This is a critical security vulnerability for a local desktop app exposing a server, because it could allow a malicious public website to make unauthorized API calls to the local app (using the user's local credentials). Browsers block `*` with credentials, but if configured improperly, this can still bypass intended restrictions or allow any non-standard origin.
**Prevention:** Always restrict `.allowed_origin()` to explicitly trusted origins (e.g., `http://localhost:1420`, `http://localhost:3456`) and avoid wildcard origin configurations, especially when credential support is enabled.
