## 2024-05-24 - IDOR in Agent Upsert
**Vulnerability:** The `upsert_agent` method indiscriminately updated `name` and `description` based on untrusted HTTP headers (`X-Agent-Id`, `X-Agent-Name`) on every request.
**Learning:** A malicious user could spoof the `X-Agent-Id` of another agent and change its name/description by providing a new `X-Agent-Name` header, because the `ON CONFLICT DO UPDATE` clause overwrote these fields.
**Prevention:** Only update non-sensitive fields (like `last_active`) on conflicts, and treat initial creation as the source of truth for name/description when relying on untrusted headers.
