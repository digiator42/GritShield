Dependency Injection (IoC) System

GritShield has two ways to declare dependencies. **Paradigm A** (dynamic) discovers
components via `inventory` at boot, builds them lazily through factories in
`CONTEXT`, and costs one `TypeId` lookup per injected value. **Paradigm B** (strict)
declares one typed `WireContainer` struct whose fields are turned into
`HasComponent<T>` trait impls, so rustc proves the graph at compile time.

Both feed the same handler injection syntax: a handler simply declares `Arc<T>` or
`T: Clone` parameters. Naming a container (`container = AppContainer`) enforces a
compile-time `HasComponent<T>` bound on that handler; leaving it out falls back to
a runtime lookup across the compile-time container and `CONTEXT`. The two paradigms
can be mixed in one binary — `examples/dependency_injection` and
`examples/DI_compile_time` show both.

## **Paradigm A:**

**Dynamic / Inventory Magic** (The Spring Boot Way)

### `#[component]` 

Constructor-Based Injection

```rust

pub struct PaymentService {
    api_key: String,
}

#[component]
impl PaymentService {
    pub fn new() -> Self {
        Self {
            api_key: "sk_live_...".to_string(),
        }
    }

    pub async fn process_payment(&self, amount: f64) -> Result<PaymentResult> {
        // Business logic
    }
}
```

But here, since PaymentService relies on DatabasePool we need to register DatabasePool as a dependency as well, otherwise di container would panic at boot.

```rust

pub struct DatabasePool;

#[component]
impl DatabasePool {
    pub fn new() -> Self {
        DatabasePool {}
    }

    pub async fn execute(&self, str: &str) {
        println!("Executing...");
    }
}

pub struct PaymentService {
    api_key: String,
    db: Arc<DatabasePool>,
}

#[component]
impl PaymentService {
    pub fn new(db: Arc<DatabasePool>) -> Self {
        Self {
            api_key: "sk_live_...".to_string(),
            db,
        }
    }

    pub async fn process_payment(&self, amount: f64) -> Result<PaymentResult> {
        // Business logic
    }
}
```

### `GritComponent`

Field-Based Injection

`GritComponent` registers exactly the same kind of `CONTEXT` entry as
`#[component]`, but reads the dependencies off struct fields instead of a
constructor. Reach for it when the type is mostly a bag of collaborators and a
`new` would be nothing but a field list.

```rust

#[derive(GritComponent)]
pub struct OrderController {
    pub db: Arc<DatabasePool>,   // Needs to be annotated as well
    pub ps: Arc<PaymentService>, // Needs to be annotated as well
    pub config: Arc<AppConfig>,  // Needs to be annotated as well
}

#[controller("/api/orders")]
impl OrderController {
    // The only change here is `self`, you can access
    #[get("/")]
    pub async fn list_orders(&self, ctx: RequestContext) -> Response {
        self.db.execute("SELECT * FROM orders").await;
        Response::ok("Orders listed")
    }

    // Or inject directly into handler methods!
    #[post("/checkout")]
    pub async fn checkout(
        ctx: RequestContext,
        payment_service: Arc<PaymentService>, // Auto-injected!
    ) -> Response {
        let amount = ctx.json::<CheckoutRequest>().await?.amount;
        payment_service.process_payment(amount).await?;
        Response::ok("Checkout complete")
    }
}
```

### Skipping Dependency Injection

`#[grit(skip)]` (also `#[component(skip)]`) removes a field from the DI graph. It initializes the field with `<T as GritSkippable>::skipped()`, implemented for `Option<T>` (`None`) and `MaybeUninit<T>` (uninitialized). Any other type is a compile error.

```rust
#[derive(Clone, GritComponent)]
pub struct RedisService {
    #[grit(skip)]
    pub client: Option<redis::Client>,
}
```

For third-party clients, prefer registering the real value with `inject!(redis::Client, client)` over skipping.

### Explicit Registration

`#[prebuilt]` is the declarative replacement for `inject!`: annotate a zero-arg builder function or an `impl` with `build()`/`new()`, and it publishes the graph entry and registers the constructed value into `CONTEXT` at startup — no call in `main` needed. Sync or `async`, plain value or `Result<T, E>` are supported.

```rust
#[prebuilt]
fn redis_client() -> Result<redis::Client, redis::RedisError> {
    redis::Client::open("redis://127.0.0.1:6379/")
}
```

`inject!(T, value)` remains available for imperative registration inside `main` (before `Router::new()`). `mark_injectable!` is a compatibility no-op.

```rust
async fn auto_wire() {
    let redis_url = "redis://127.0.0.1:6379/";
    inject!(RedisService, RedisService::new(redis_url).unwrap());
    inject!(AppConfig, AppConfig { max_connections: 100, timeout_seconds: 30 });
}
```

`inject!` must run **before** `Router::new()`: `inventory::submit!` publishes the graph entry at process start, but the boot hooks inside `Router::new()` resolve the *value* at that point. Moving `inject!` below it fails with:

```text
Critical Bootstrap DI Fault: Failed to resolve dependency 'AppConfig'
required by component 'PaymentService'
```

## **Paradigm B:**

**Strict Container** (`HasComponent<T>` trait bounds)

**Compile-time refers to the proof, not to every lookup.** When you name a
container (`container = AppContainer`) or call `Type::wire(&container)`, rustc
checks `C: StrictContainer + HasComponent<T>` for every dependency. Remove a
field from the container and the build fails.

There are **no global statics**. You attach `Arc<C>` to the router with
`Router::with_container(container)`; the router copies it onto `RequestContext`
per request. A `container = C` route calls `ctx.resolve_strict::<C, T>()` — one
`downcast_ref::<C>()` then a statically dispatched `Arc::clone` per dependency.
`Router::with_container` also mounts only the auto-routes declared for `C`, so
two containers never collide.

### 1. Declare the container

`#[derive(WireContainer)]` emits `StrictContainer` and one
`HasComponent<T>` impl per field. `Arc<T>` fields clone the shared handle; plain
`T: Clone` fields are wrapped in a new `Arc` on each resolution, so prefer
`Arc<T>` for shared state and plain fields for cheap value types.
`#[grit(skip)]` excludes a field from the graph entirely.

```rust
use gritshield::prelude::*;
use gritshield::WireContainer;

#[derive(Clone, WireContainer)]
pub struct AppContainer {
    pub db: Arc<DatabasePool>,
    pub config: Arc<AppConfig>,
    pub service: Arc<OrderService>,
}
```

Multiple container types can coexist; each router holds one.

### 2. Attach it to the router in `main`

`Router::with_container` takes `Arc<C>`, publishes `C`'s components for
keyword-less routes, and mounts only the auto-routes declared for `C`.

```rust
#[launch]
async fn main() {
    let db = Arc::new(DatabasePool::connect("postgres://localhost/orders").await.unwrap());
    let config = Arc::new(AppConfig::from_env());
    let service = Arc::new(OrderService::new(db.clone()));

    let container = Arc::new(AppContainer { db, config, service });

    Shield::build()
        .router(Router::with_container(container))
        .launch();
}
```

### 3. Strict routes — `container = C`

Name the container on a handler or controller to get a compile-time
`HasComponent<T>` proof. Injected parameters can be `Arc<T>` or `T: Clone`;
only `RequestContext` is passed by the router.

```rust
#[get("/health", container = AppContainer)]
async fn health(config: AppConfig) -> Response {
    Response::ok(format!("{} is healthy", config.app_name))
}

#[controller("/api", container = AppContainer)]
impl OrderController {
    #[get("/orders/:id")]
    async fn get_order(&self, ctx: RequestContext, service: Arc<OrderService>) -> Response {
        let id = ctx.param("id").unwrap_or("0").parse::<u64>().unwrap_or(0);
        Response::ok(service.checkout(id))
    }
}
```

For a controller with `&self`, the struct derives `#[derive(GritWire)]` so
`Self::wire(ctx.container::<C>())` builds it from `C`'s fields with rustc-checked
bounds. For parameter-only injection, `GritWire` is not needed.

If `OrderService` is missing from `AppContainer`, compilation fails:

```text
error[E0277]: the trait bound `AppContainer: HasComponent<OrderService>` is not satisfied
```

### 4. Falling back to runtime (no `container = C`)

Omit the keyword and the handler resolves injected parameters automatically:

```rust
#[get("/new")]
async fn new_route(service: Arc<OrderService>) -> Response {
    Response::ok(service.checkout(0))
}
```

Resolution order is `ctx.wire_resolve::<T>()` (components of the router's
container) then `CONTEXT.resolve::<T>()` (Paradigm A / `#[prebuilt]`). This is a
**runtime `TypeId` lookup** with no handler-site `HasComponent<T>` bound:
`WireContainer` proved its own fields at derive time, and `AutoWire::verify()`
checks every handler's `DependencyEdge` at boot, so a missing dependency fails
at boot or first request rather than at compile time.

| Mode | Proof | Dispatch | Wiring in `main` |
|---|---|---|---|
| `container = C` | rustc `HasComponent<T>` | `downcast_ref::<C>()` + static `Arc::clone` | `Router::with_container` |
| Keyword-less | boot `AutoWire::verify()` | `TypeId` lookup, then `CONTEXT` fallback | `Router::with_container` |
| `Type::wire(&container)` + `.route(...)` | rustc `HasComponent<T>` | static, no router container needed | manual routes |

## What Happens When a Dependency is Missing?

### Paradigm A (dynamic)

Verification happens inside `Router::new()` (you never call
`boot_di_container` yourself), before any connection is accepted. Every missing
edge is reported at once:

```text
GritShield DI graph is incomplete (2 missing dependencies):
  - 'InvoiceService' requires 'DatabasePool', but nothing registered that type. Add #[component] / #[derive(GritComponent)] to it, or register it explicitly with #[prebuilt].
  - 'PaymentService' requires 'DatabasePool', but nothing registered that type.
```

A handler parameter whose type was never registered fails at boot (`verify()`)
or on first request (`CONTEXT.resolve()` panic).

### Paradigm B (strict)

With `container = C` or `Type::wire(&container)`, a missing field is a **hard
compile error** naming `HasComponent<T>`. With keyword-less routes, the same
missing type is caught at boot by `AutoWire::verify()` instead.

## Runnable Example

`examples/dependency_injection` runs both paradigms in a single binary on port
`8085` - no database, no Redis, no session - and serves the container's own
Mermaid graph at `/api/billing/graph`:

```bash
cargo run --manifest-path examples/dependency_injection/Cargo.toml
```

| Route | Shows |
|-------|-------|
| `POST /api/billing/charge` | constructor-injected service as a handler argument, plus `AppConfig` rejection |
| `GET /api/billing/invoice/:customer` | field-injected service on a `#[controller]` |
| `GET /api/billing/graph` | `AutoWire::export_mermaid()` - the graph including handler edges |
| `GET /api/strict/info` | a `#[derive(GritWire)]` controller holding a cloned config |
| `POST /api/strict/refund` | a wired controller calling a `#[component]` service |
