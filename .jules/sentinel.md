## 2024-05-18 - Missing Rate Limiting in Sensitive Endpoints
**Vulnerability:** Sensitive API endpoints (`/api/context/{service}` and `/api/actions/report`) lacked explicit rate limiting checks despite the rate limiter being initialized in the app state.
**Learning:** Initializing a rate limiter middleware or object does not inherently enforce it on routes unless explicitly called or mounted as middleware in the request lifecycle.
**Prevention:** Explicitly invoke `state.rate_limiter.check_limit(agent_id)` within handler functions or register the rate limiter as actual Actix middleware for all routes.
