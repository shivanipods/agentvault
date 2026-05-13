## 2024-05-13 - [Panic vulnerability due to uppercase HTTP header lookups in Actix-web]
**Vulnerability:** A Denial of Service (DoS) vulnerability via Actix-web request header panic.
**Learning:** `actix-web` (via the `http` crate) requires header names to be strictly lowercase when using `req.headers().get("...")`. Using `.get("X-Agent-Id")` or `.get("X-Agent-Name")` causes a panic during parsing, enabling an attacker to crash the application by accessing any endpoint utilizing these headers.
**Prevention:** Always use lowercase strings (e.g., `"x-agent-id"`) when interacting with `HeaderMap` in Actix-web.
