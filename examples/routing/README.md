# Routing

Declarative controllers and path params, middleware, after-hooks, and custom `#[catch]` pages.

```bash
cargo run --manifest-path examples/routing/Cargo.toml   # http://127.0.0.1:8081
```

```bash
curl http://127.0.0.1:8081/
curl http://127.0.0.1:8081/api/users/42
curl http://127.0.0.1:8081/api/users/profile
curl "http://127.0.0.1:8081/api/search?q=rust&tag=a&tag=b"
curl -i http://127.0.0.1:8081/api/items/7
curl -i -X PUT http://127.0.0.1:8081/api/items/7
curl -i -H "X-Api-Key: dev-key" http://127.0.0.1:8081/secure/report
curl -i http://127.0.0.1:8081/no-such-route
```

- `Router::new()` discovers every `#[get]` / `#[controller]` handler; `main.rs` only wires middleware and dumps the trie.
- `:id` captures one segment; an exact route beats `:id` regardless of declaration order.
- A path with the wrong verb answers `405` with `Allow`, not `404`.
- `#[controller("/api")]` concatenates prefixes — sub-paths need their own leading `/`.
- Middleware runs in registration order; `Next(None)` preserves session state set by an earlier layer.
- Middleware sets response headers through `ctx.headers`; handlers use `Response::with_header`.
- `#[catch(status = 404 | 405)]` replaces the error body; keep `ctor` as a direct dependency for its startup hook.
