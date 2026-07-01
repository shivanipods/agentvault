## 2024-07-01 - [CORS] Overly Permissive CORS Configuration
**Vulnerability:** The API server used `.allow_any_origin()`, which allows any website to make cross-origin requests to the local API server.
**Learning:** Local development servers sometimes use `allow_any_origin()` for convenience, especially when agents might connect from dynamic ports. However, this creates a significant security risk where any website a user visits could interact with the local agent API.
**Prevention:** Use `.allowed_origin_fn` to explicitly check and whitelist safe local origins (e.g., checking if the origin starts with `http://localhost:`, `http://127.0.0.1:`, or equals `tauri://localhost`) to accommodate dynamic ports securely without opening up the API to the entire internet.
