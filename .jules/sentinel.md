## 2024-06-08 - Overly Permissive CORS Configuration
**Vulnerability:** Actix-web CORS was configured with `.allow_any_origin()` alongside `supports_credentials()`.
**Learning:** Using allow_any_origin with credentials in Actix can lead to cross-origin resource sharing vulnerabilities, exposing the API to malicious websites.
**Prevention:** Explicitly whitelist required origins (e.g., localhost ports) instead of using wildcards for CORS policies.
