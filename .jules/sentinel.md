## 2023-10-24 - Fix DoS in Actix-Web API Handlers
**Vulnerability:** API endpoints were susceptible to DoS via missing rate limit checks (allowing database exhaustion) and an Actix-web panic triggered by passing uppercase letters (e.g., "X-Agent-Id") to `req.headers().get()`.
**Learning:** Rate limiters initialized in `AppState` do nothing unless explicitly invoked in the handlers. Additionally, Actix-web `HeaderMap::get()` strictly requires lowercase string arguments and will panic otherwise, which can be easily exploited to crash the server.
**Prevention:** Always invoke `check_limit` on sensitive endpoints before executing expensive operations like DB inserts. Always use strictly lowercase strings when querying headers in Actix-web.
