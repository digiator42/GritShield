# Compile-Time DI

`WireContainer` + `GritWire` + `container = AppContainer` on routes. Missing dependencies are compile errors via `HasComponent<T>`; no runtime registry.

```bash
cargo run --manifest-path examples/DI_compile_time/Cargo.toml
curl localhost:8095/health
curl localhost:8095/api/orders/42
```

- `#[derive(WireContainer)]` requires `Arc<T>` fields and generates `HasComponent<T>` plus `set_global()` / `get_global()`.
- Call `AppContainer::set_global(...)` in `main` before launching; routes resolve components from the compile-time container first, then runtime DI.
- Inject any container component into a normal handler (`#[get("/new")] async fn new_route(service: Arc<OrderService>)`), or strictly prove it with `#[get("/", container = AppContainer)]` / `#[controller("/api", container = AppContainer)]`.
- Runtime DI (`#[component]`, `#[derive(GritComponent)]`) is independent and unchanged.
