## 2025-05-18 - IDOR vulnerability in Agent Update
**Vulnerability:** IDOR in Agent Upsert endpoint
**Learning:** Any client could update the agent name or description simply by passing an 'X-Agent-Id' header without proper authorization/authentication. The `upsert_agent` function uses ON CONFLICT DO UPDATE blindly.
**Prevention:** Remove 'name = excluded.name, description = excluded.description' from the ON CONFLICT clause so it only updates 'last_active' when a client makes a request, or implement a secure agent registration flow.
