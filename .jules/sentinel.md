## 2024-05-24 - [IDOR in agent registration]
**Vulnerability:** Untrusted `x-agent-id` headers could indiscriminately overwrite the `name` and `description` fields of existing agents.
**Learning:** `ON CONFLICT DO UPDATE` must not indiscriminately overwrite attributes based on untrusted inputs.
**Prevention:** Do not update agent properties indiscriminately on conflict.
