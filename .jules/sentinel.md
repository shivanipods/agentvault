## 2024-05-24 - Fix IDOR in upsert_agent
**Vulnerability:** Untrusted `X-Agent-Id` and `X-Agent-Name` headers allowed overwriting existing agent names and descriptions via the `ON CONFLICT DO UPDATE` clause in `Repository::upsert_agent`.
**Learning:** `upsert` operations in database repositories must carefully consider whether all fields should be updated on conflict, especially when driven by unauthenticated or untrusted input like HTTP headers.
**Prevention:** Restrict `ON CONFLICT` updates to only safe, tracking fields like `last_active`. Avoid updating user-visible details (name, description) derived from volatile request metadata once the record is created.
