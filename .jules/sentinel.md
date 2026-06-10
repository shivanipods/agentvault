## 2024-06-10 - Overly Permissive CORS
**Vulnerability:** The Actix-web CORS configuration used `.allow_any_origin()` alongside `.supports_credentials()`, exposing the API to cross-origin attacks.
**Learning:** It was added for local development convenience ("agents can be on any port"), but bypassed the explicit localhost whitelist.
**Prevention:** Always explicitly whitelist required origins instead of using wildcards, especially when credentials are supported.
