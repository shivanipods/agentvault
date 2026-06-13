## 2024-05-15 - Overly Permissive CORS Configuration
**Vulnerability:** The API used `.allow_any_origin()` combined with `.supports_credentials()` in its Actix-web CORS configuration.
**Learning:** Allowing any origin with credentials exposes the application to severe cross-origin vulnerabilities, allowing any site to access sensitive data.
**Prevention:** Explicitly whitelist trusted origins (e.g., specific localhost ports) instead of using wildcards for CORS when credentials are required.
