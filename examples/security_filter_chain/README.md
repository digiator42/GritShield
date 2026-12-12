# Security Filter Chain

Two declarative Spring-style chains: JWT for `/api/**`, signed session + CSRF for everything else.

```bash
cargo run --manifest-path examples/security_filter_chain/Cargo.toml   # http://127.0.0.1:8090
```

Startup prints an Admin and a User bearer token. No chain is wired by hand: `Router::new()` discovers both `#[security_chain]` declarations and sorts them by `order`; first match wins.

```bash
curl -i http://127.0.0.1:8090/api/public/ping
curl -i http://127.0.0.1:8090/api/public/ping -H "Authorization: Bearer nope"
curl -i http://127.0.0.1:8090/api/me -H "Authorization: Bearer $ADMIN"
curl -i http://127.0.0.1:8090/api/admin/panel -H "Authorization: Bearer $ADMIN"
curl -i -c cookies.txt -X POST http://127.0.0.1:8090/auth/login
curl -i -b cookies.txt http://127.0.0.1:8090/account/me
curl -i -b cookies.txt http://127.0.0.1:8090/admin/dashboard
TOKEN=$(curl -s -b cookies.txt http://127.0.0.1:8090/auth/session | jq -r .csrf_token)
curl -i -b cookies.txt -X POST http://127.0.0.1:8090/account/update -H "X-CSRF-Token: $TOKEN"
```

- `api` (`order = 10`) matches `/api/**`; `web` (`order = 20`) matches `/**`.
- Public rules skip authorization, not filter authentication — a malformed token is still rejected.
- `/api/items` POST needs `Admin`; other API paths need only authentication.
- Anonymous `/account/me` redirects `303` to `/auth/login`; a non-Admin session gets `403` on `/admin/dashboard`.
- `ChainStamp` shows a custom filter's `on_response`; the demo secret is hard-coded — read it from config in production.
