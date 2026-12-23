# Trait-Bound DI

`WireContainer` + `HasComponent<T>` trait bounds. Compile-time *proof*, no global state.

```bash
cargo run --manifest-path examples/dependency_injection/trait_bound/Cargo.toml
curl localhost:8095/health
curl localhost:8095/api/orders/42
```

- `#[derive(WireContainer)]` turns each field (`Arc<T>` or plain `T: Clone`) into `HasComponent<T>` and implements `WireContainerComponents`.
- Attach the container with `Router::with_container(Arc::new(container))`: it copies `Arc<C>` onto `RequestContext` and mounts only auto-routes declared for `C`.
- `container = AppContainer` on `#[get]` / `#[controller]` checks `HasComponent<T>` at compile time (hard error if missing); dispatch uses `ctx.resolve_strict::<C, T>()` / `ctx.container::<C>()`.
- Keyword-less handlers (`#[get("/new")]`) resolve from `ctx.wire_resolve::<T>()`, then fall back to runtime `CONTEXT`; missing deps are caught by `AutoWire::verify()` at boot.
