## 2025-01-20 - Overly Permissive CORS Configuration
**Vulnerability:** The API CORS configuration used `.allow_any_origin()` alongside explicit `.allowed_origin()` entries and `.supports_credentials()`.
**Learning:** Using `.allow_any_origin()` defeats the purpose of explicit whitelists and can expose the API to unauthorized cross-origin requests, especially when credentials are supported.
**Prevention:** Always restrict CORS explicitly to known local origins or domains and never combine `.allow_any_origin()` with `.supports_credentials()` for sensitive endpoints.
