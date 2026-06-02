## 2024-06-02 - Fix IDOR in Agent Upsert
**Vulnerability:** Untrusted `x-agent-id` headers could overwrite existing agent names and descriptions via the `upsert_agent` method.
**Learning:** The database blindly trusted client-provided headers to update agent metadata on conflict, enabling Insecure Direct Object Reference (IDOR).
**Prevention:** Do not overwrite sensitive fields (`name`, `description`) in `ON CONFLICT DO UPDATE` clauses when the primary key or update data comes from untrusted HTTP headers.
