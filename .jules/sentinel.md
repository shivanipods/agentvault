## 2025-05-18 - [Localhost API Rate Limiting Pattern]
**Vulnerability:** Missing rate limiting on sensitive API endpoints (`get_context`, `report_action`) could allow a rogue local agent to spam the password manager CLI or database.
**Learning:** In a localhost-only environment, standard IP-based rate limiting is ineffective (all traffic is `127.0.0.1`). Authentication via `X-Agent-Id` (even if self-asserted) is the only distinguishing factor for local processes.
**Prevention:** Implemented in-memory rate limiting keyed by `X-Agent-Id` to throttle per-agent requests, enforcing "good citizenship" among local agents.
