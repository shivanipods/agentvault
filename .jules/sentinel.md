# Sentinel Security Journal

## 2025-02-19 - Missing Rate Limiting Vulnerability
**Vulnerability:** The API endpoints were completely exposed without any rate limiting, allowing a malicious agent or script to brute-force credentials or DoS the application.
**Learning:** Localhost-only applications often neglect rate limiting under the assumption that "local is safe," but malicious local processes (or compromised agents) can still abuse the API.
**Prevention:** Always implement rate limiting on sensitive endpoints, even for local-only apps. Added `RateLimiter` middleware to `server.rs`.

## 2025-02-19 - Insecure Direct Object Reference (IDOR) / Auth Bypass
**Vulnerability:** The `upsert_agent` method in `Repository` allows any client to register or update an agent's details simply by providing an `X-Agent-Id` header. There is no verification that the client actually owns that identity.
**Learning:** Relying solely on client-provided headers for identity without a cryptographic signature or API key allows for trivial impersonation.
**Prevention:** Implement API key authentication or require agent registration via a secure channel before allowing updates.

## 2025-02-19 - SQL Injection Risk in Search/Filter (Hypothetical)
**Vulnerability:** While `rusqlite` handles parameter binding well, manual string concatenation for dynamic queries (like filters) can introduce SQLi.
**Learning:** Even with safe libraries, developer patterns can re-introduce risks.
**Prevention:** Always use parameterized queries, never string formatting for SQL.

## 2025-02-19 - Missing Input Validation on Action Reporting
**Vulnerability:** The `report_action` endpoint accepts arbitrary strings for `service`, `action`, etc., without length limits or sanitization.
**Learning:** Unbounded string inputs can lead to database bloat or denial of service via memory exhaustion.
**Prevention:** Add input validation layers (e.g., `validator` crate) to DTOs.
