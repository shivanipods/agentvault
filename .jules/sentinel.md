## 2024-05-24 - Overly Permissive CORS
**Vulnerability:** The API allowed any origin using `.allow_any_origin()` while supporting credentials, leading to potential Cross-Origin Resource Sharing (CORS) vulnerabilities.
**Learning:** It was added for local development without restricting origins securely.
**Prevention:** Always explicitly whitelist required origins and avoid `.allow_any_origin()`.
