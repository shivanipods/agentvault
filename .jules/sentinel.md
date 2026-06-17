## 2024-06-17 - [Remove overly permissive CORS wildcard]
**Vulnerability:** The API server used `.allow_any_origin()` alongside `.supports_credentials()`, which creates a critical cross-origin vulnerability allowing malicious websites to perform authenticated requests or read sensitive data.
**Learning:** Using wildcard CORS with credentials is a dangerous anti-pattern, especially for local desktop agents that might handle sensitive credentials.
**Prevention:** Explicitly whitelist required origins (e.g., localhost ports) and avoid `.allow_any_origin()` in CORS configurations.
