# Dependency Injection

Two independent DI engines in one binary: a dynamic container and a compile-time container.

```bash
cargo run --manifest-path examples/dependency_injection/Cargo.toml
```

```bash
curl -X POST localhost:8085/api/billing/charge -H 'Content-Type: application/json' -d '{"amount_cents":4200}'
curl localhost:8085/api/billing/invoice/acme
curl localhost:8085/api/billing/graph
curl localhost:8085/api/strict/info
curl -X POST localhost:8085/api/strict/refund -H 'Content-Type: application/json' -d '{"amount_cents":4200}'
```

- Dynamic: `#[component]` on an impl with `pub fn new(...)`, or `#[derive(GritComponent)]` for a bag of collaborators. Handler parameters such as `Arc<PaymentService>` are resolved by the route macro.
- `mark_injectable!(AppConfig);` at module scope plus `inject!(AppConfig, value);` before `Router::new()` register values the container cannot build. A non-`Arc` constructor parameter is cloned from the container.
- Compile-time: `#[derive(WireContainer)]` (fields must be `Arc<T>`) + `#[derive(GritWire)]`, then `Type::wire(&container)`. Missing pieces are compile errors.
- `GET /api/billing/graph` returns the dynamic graph as Mermaid (`AutoWire::export_dot()` gives Graphviz).
- `#[grit(skip)]` zero-initializes a field; use it only for `Option`/`MaybeUninit`-style fields.
- `src/components.rs` defines the services, `src/dynamic.rs` the dynamic handlers, `src/strict.rs` the wired controller and its manual routes.
