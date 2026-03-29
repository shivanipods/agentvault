## 2024-03-29 - [HIGH] Missing Rate Limiting on Sensitive API Endpoints
**Vulnerability:** The rate limiter object instantiated in `AppState` was fully bypassed, as it was not explicitly called within the Actix request handlers for sensitive endpoints (`get_context`, `report_action`). This creates a Denial of Service (DoS) and potential abuse vulnerability.
**Learning:** In Actix-web architecture within this codebase, adding a rate limiter object to the shared state (`AppState`) does not automatically enforce it globally or act as middleware.
**Prevention:** Always ensure rate limiting functions (like `check_limit`) are explicitly invoked inside handler methods, or formally register rate-limiting logic as global Actix middleware to ensure blanket coverage.
