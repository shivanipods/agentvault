## 2024-05-18 - Overly Permissive CORS Configuration
**Vulnerability:** The API server configured with `.allow_any_origin()` while also using `.supports_credentials()`.
**Learning:** Using `.allow_any_origin()` with credentials enables CSRF and cross-origin data exposure from any origin if the user has active session/credentials or accesses the API from a vulnerable browser setup. Actix-web actually panics/disables `.allow_any_origin()` if `.supports_credentials()` is true in modern versions, but even if it didn't, or if we ignore `supports_credentials`, allowing *any* origin is an overly permissive CORS configuration.
**Prevention:** Explicitly list allowed origins, especially for an application accessing local vaults/credentials.
