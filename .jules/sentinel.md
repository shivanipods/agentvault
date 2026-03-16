## 2024-05-20 - Fix IDOR in agent upsert
**Vulnerability:** The API blindly updated agent names and descriptions using untrusted `X-Agent-Name` headers when the agent ID already existed.
**Learning:** `ON CONFLICT DO UPDATE` queries can act as an Insecure Direct Object Reference (IDOR) vector if arbitrary user input is used to overwrite fields on existing records. Untrusted fields should not overwrite trusted fields.
**Prevention:** Only update harmless metadata (like `last_active` timestamps) during implicit upserts on access or log tracking. Require explicit, authenticated administrative endpoints to update actual entity details.
