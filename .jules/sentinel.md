## 2024-05-24 - [Overly Permissive CORS Configuration]
**Vulnerability:** The Actix-web API CORS configuration in `agentvault-app/src-tauri/src/api/server.rs` used `.allow_any_origin()`, allowing any origin to make requests to the API.
**Learning:** Using `.allow_any_origin()` bypasses the protections intended by CORS, which can lead to Cross-Origin Resource Sharing vulnerabilities.
**Prevention:** Ensure explicit whitelisting of trusted origins (like localhost ports) instead of allowing all origins.
