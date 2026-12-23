# Dynamic DI

`#[component]`, `#[derive(GritComponent)]`, and `#[prebuilt]` with the runtime `CONTEXT` container.

```bash
cargo run --manifest-path examples/dependency_injection/dynamic/Cargo.toml
curl -X POST localhost:8085/api/billing/charge -H 'Content-Type: application/json' -d '{"amount_cents":4200}'
curl localhost:8085/api/billing/invoice/acme
curl localhost:8085/api/billing/graph
```

- `#[component]` on an impl with `pub fn new(...)` registers a lazy factory; dependencies resolve on demand regardless of boot order.
- `#[derive(GritComponent)]` injects via struct fields; non-`Arc` fields are cloned out of the container.
- `#[prebuilt]` on a zero-arg builder function or `impl` with `build()`/`new()` registers pre-configured or third-party values at startup.
- Injected handler parameters (`Arc<PaymentService>`, `AppConfig`) are resolved by the route macro; `AutoWire::verify()` checks the graph at boot inside `Router::new()`.
- `GET /api/billing/graph` returns Mermaid (`AutoWire::export_dot()` gives Graphviz).
- `#[grit(skip)]` uses `GritSkippable::skipped()` (`Option`/`MaybeUninit` only); other types fail to compile.
