## 2024-05-18 - IDOR in upsert_agent
**Vulnerability:** The upsert_agent method indiscriminately overwrites agent name and description with untrusted data on conflict.
**Learning:** Using ON CONFLICT DO UPDATE clauses without validation leads to Insecure Direct Object Reference (IDOR).
**Prevention:** Only update safe fields like last_active, and avoid overwriting sensitive profile fields without proper authorization.
## 2024-05-18 - Overly Permissive CORS Configuration
**Vulnerability:** The API server used `.allow_any_origin()`, which is a critical security risk allowing any website to make authenticated requests.
**Learning:** Never use wildcard or any origin allowed in combination with credentials.
**Prevention:** Explicitly whitelist allowed origins for CORS.
