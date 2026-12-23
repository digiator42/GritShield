# Trait-Bound DI

`WireContainer` + `HasComponent<T>` trait bounds. Compile-time *proof*, runtime dispatch through a global container.

```bash
cargo run --manifest-path examples/dependency_injection/trait_bound/Cargo.toml
curl localhost:8095/health
curl localhost:8095/new
curl localhost:8095/api/orders/42
```

- `#[derive(WireContainer)]` turns each field (`Arc<T>` or plain `T: Clone`) into `HasComponent<T>` and adds `set_global()` / `get_global()`.
- Call `AppContainer::set_global(...)` in `main` before launching.
- `container = AppContainer` on `#[get]` / `#[controller]` checks `HasComponent<T>` at compile time (hard error if missing); dispatch does one `get_global()` lookup then a static `Arc::clone`.
- Keyword-less handlers (`#[get("/new")]`) resolve from `set_global()` components, then fall back to runtime `CONTEXT`; missing deps are caught by `AutoWire::verify()` at boot.
- Multiple container types can coexist; each route selects one with `container = C`.
