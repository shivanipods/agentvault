## 2025-05-23 - Missing Content Security Policy
**Vulnerability:** The application was configured with "csp": null in tauri.conf.json, allowing unrestricted resource loading and script execution.
**Learning:** Tauri v2 applications may default to or be configured with null CSP during development, leaving a critical security gap if not explicitly secured.
**Prevention:** Always enforce a strict CSP in tauri.conf.json that explicitly allows only necessary origins (e.g., local API, specific fonts) and denies everything else.
