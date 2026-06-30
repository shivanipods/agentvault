## 2024-05-18 - [Fix Overly Permissive CORS]
**Vulnerability:** The API server had `allow_any_origin()` enabled in its CORS configuration, allowing requests from any domain, which could lead to cross-origin attacks (like CSRF or data exfiltration) if a browser accesses the API.
**Learning:** This existed because it was enabled for "local development" but left in the production configuration.
**Prevention:** Avoid using `allow_any_origin()` in production or leaving permissive development settings in standard code paths. Use `allowed_origin` or `allowed_origin_fn` for strict origin validation.
