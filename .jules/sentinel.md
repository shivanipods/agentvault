## 2024-05-24 - [Fix Overly Permissive CORS Configuration]
**Vulnerability:** The API allowed requests from any origin (`.allow_any_origin()`), exposing local agents to cross-origin attacks (e.g., malicious websites making requests to the local API on dynamic ports).
**Learning:** Using `.allow_any_origin()` to support dynamic local ports is unsafe. Even local APIs can be targeted by web-based attackers if they aren't properly restricting the origin.
**Prevention:** Use `.allowed_origin_fn` to explicitly whitelist a pattern of safe origins (e.g., `http://localhost:*`, `http://127.0.0.1:*`) rather than allowing all origins.
