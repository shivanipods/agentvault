## 2025-02-18 - Actix Request Header Denial of Service (DoS) vulnerability via Uppercase Header Panic

**Vulnerability:**
Actix web API endpoint handlers `get_context` and `report_action` were fetching headers directly with upper-case string literals like `req.headers().get("X-Agent-Id")`. Because the underlying `http` crate rigidly expects lower-case strings and explicitly panics if any uppercase characters are passed in the `.get(...)` method, an attacker or malformed request could intentionally pass a valid header, or trigger this line of code which would then panic the thread and potentially tear down the worker or application depending on how Actix caught it, resulting in a severe Denial of Service (DoS).

**Learning:**
Unlike Node.js or standard dictionaries where accessing a missing or incorrectly cased key simply returns `None` or `undefined`, the Actix web/http crate enforces strict case validation on `HeaderName` instantiation and retrieval. Attempting to fetch a header with uppercase characters causes an immediate application panic.

**Prevention:**
Always use strictly lower-case strings when retrieving headers in Actix web (e.g., `req.headers().get("x-agent-id")`) or use predefined constants like `HeaderName::from_static("x-agent-id")`.
