# Sentinel Journal
## 2024-05-24 - Missing Authentication on API Endpoints
**Vulnerability:** The backend API in `agentvault-app/src-tauri/src/api/server.rs` lacks authentication logic for the endpoints. Any client reaching the API can access sensitive credentials.
**Learning:** Security measures such as `X-Api-Key` were mentioned in memories but not implemented in the actual code.
**Prevention:** Implement an authentication middleware or handler checks that validate API keys before granting access to sensitive data and endpoints.
## 2024-05-24 - IDOR Vulnerability in upsert_agent
**Vulnerability:** The `upsert_agent` method in `src/db/repository.rs` overwrites the `name` and `description` of an existing agent based on the provided `id` which is taken from the `X-Agent-Id` header. This allows any user to spoof an `X-Agent-Id` and modify another agent's name/description.
**Learning:** Upsert operations where the identity (ID) is untrusted can lead to Insecure Direct Object Reference (IDOR) and unauthorized data modification.
**Prevention:** Do not update existing agent properties on conflict unless the update is authenticated and authorized, or restrict upsert to insert-only/update-only-last-active.
## 2024-05-24 - Rate Limiter Check Missing
**Vulnerability:** The backend API in `agentvault-app/src-tauri/src/api/server.rs` initializes a rate limiter but never actually checks limits inside the API handlers `get_context` or `report_action`, exposing the API to Denial of Service (DoS) and abuse.
**Learning:** Initializing security features without hooking them into the request lifecycle renders them ineffective.
**Prevention:** Always verify that security features (e.g., rate limiters, auth) are actively invoked and enforcing limits within the handlers or as middleware.
