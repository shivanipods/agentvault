## 2026-05-20 - Rate Limiter Enforcement in Actix Handlers
**Vulnerability:** Rate limiters initialized in Actix AppState are inert and do not protect endpoints automatically.
**Learning:** Actix-web state must be explicitly queried and validated within individual route handlers. Merely initializing a rate limiter object in the application state does not intercept requests.
**Prevention:** Always explicitly invoke `state.rate_limiter.check_limit(agent_id)` inside the endpoint function before any state mutation or external calls.
