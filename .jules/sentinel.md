## 2024-05-24 - IDOR in Agent Upsert Logic
**Vulnerability:** The `upsert_agent` function in `src/db/repository.rs` used `ON CONFLICT(id) DO UPDATE SET name = excluded.name, description = excluded.description`. This meant any client providing a known `X-Agent-Id` could overwrite the name and description of an existing agent.
**Learning:** Overwriting descriptive fields on every access request based solely on a non-secret ID header opens up IDOR vulnerabilities and allows for malicious renaming of resources.
**Prevention:** Use `ON CONFLICT(id) DO UPDATE SET last_active = excluded.last_active` so that only the activity timestamp is updated on subsequent requests. Treat resource identity updates separately from usage logging.
