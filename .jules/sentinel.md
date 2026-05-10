## 2024-05-10 - IDOR in Agent Upsert Logic
**Vulnerability:** In `agentvault-app/src-tauri/src/db/repository.rs`, the `upsert_agent` function contained an `ON CONFLICT DO UPDATE` statement that indiscriminately updated the `name` and `description` of an agent.
**Learning:** This allowed an untrusted header (`x-agent-id`) to arbitrarily overwrite the name and description of an existing agent. By substituting an ID, a malicious actor could completely rename another agent.
**Prevention:** In SQL upserts where conflict indicates the object already exists, ensure immutable or sensitive fields are not overwritten by incoming requests. We modified the logic to only update the `last_active` field while leaving `name` and `description` intact by referencing `agents.name` and `agents.description`.
