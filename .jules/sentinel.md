## 2025-05-15 - Prevent IDOR in agent registration
**Vulnerability:** Agent fields (`name`, `description`) could be overwritten by any request specifying an existing `x-agent-id`.
**Learning:** Using `ON CONFLICT DO UPDATE` to indiscriminately overwrite fields based on user-provided headers creates an Insecure Direct Object Reference (IDOR) vulnerability.
**Prevention:** Only update safe fields (like `last_active`) on conflict when the identifier is unauthenticated or user-provided.
