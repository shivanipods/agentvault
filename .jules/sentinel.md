## 2025-02-27 - [Overly Permissive CORS Policy]
**Vulnerability:** The API CORS configuration used `.allow_any_origin()` while also explicitly `.supports_credentials()`. This breaks actix-web's security assertions, and generally allows cross-origin requests from any site, which could potentially read sensitive data or impersonate the user.
**Learning:** The `allow_any_origin()` with `supports_credentials()` is dangerous as it allows any origin to send requests with credentials (cookies, auth headers).
**Prevention:** Avoid `allow_any_origin()` altogether. Specify only the explicitly allowed, trusted origins (e.g. `http://localhost:1420`, `http://localhost:3456`, etc.).
