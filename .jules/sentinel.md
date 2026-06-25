## 2024-06-25 - Rate Limiting Enforcement Missing
**Vulnerability:** Missing rate limiting enforcement on sensitive endpoints (/api/context and /api/actions/report). The rate limiter logic existed but was never invoked.
**Learning:** Security controls are only effective if actively enforced. Unused code does not provide protection.
**Prevention:** Always verify that newly implemented security middlewares or modules are actually hooked up to the application routes.
