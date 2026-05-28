## 2024-05-28 - Missing Rate Limiting Implementation
**Vulnerability:** The API endpoints get_context and report_action initialized a rate limiter but failed to invoke it, allowing unthrottled requests.
**Learning:** State-initialized rate limiters in Actix-web are inert unless explicitly checked within individual route handlers before processing.
**Prevention:** Always verify that initialized security middleware or limiters are explicitly invoked within the execution path of sensitive handlers.
