## 2024-05-24 - Overly Permissive CORS Configuration
**Vulnerability:** The API allowed requests from any origin (`.allow_any_origin()`).
**Learning:** Using `allow_any_origin()` in development was intended for local agents but introduces a high security risk by exposing the API to Cross-Origin Resource Sharing attacks.
**Prevention:** Explicitly whitelist allowed origins (like `http://localhost:1420` and `http://localhost:3456`) and never use `allow_any_origin()` in production-like configurations.
