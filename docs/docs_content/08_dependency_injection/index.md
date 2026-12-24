# Two Worlds of Dependency Injection

GritShield has one DI question to answer: **where do an object's dependencies come from?** There are two answers, and you can use either or both in the same binary.

- **World A — Dynamic (self-wiring):** components register themselves; the framework discovers and builds them at boot.
- **World B — Strict (typed container):** you declare one typed container struct; the compiler proves every dependency against it.

Both feed the same handler syntax — a handler just declares the `Arc<T>` or `T: Clone` parameters it needs. They differ in **when the graph is proven, where the values live, and what a missing dependency costs you**.

For code, see the [Macro Library](../05_macros_library/dependency_injection_macros.md). Runnable apps live in `examples/dependency_injection/dynamic` and `examples/dependency_injection/trait_bound`.

## The Comparison

| | World A — Dynamic | World B — Strict |
|---|---|---|
| **Mental model** | Spring `@Autowired`: annotate a type, the container finds it | Plain Rust constructor whose signature is checked against a typed container |
| **You declare** | `#[component]`, `#[derive(GritComponent)]`, `#[prebuilt]` | `#[derive(WireContainer)]` (one struct listing your top-level deps) |
| **Container** | Global `CONTEXT`, populated by `inventory` hooks at boot | `Arc<C>` on the router via `Router::with_container`; no globals |
| **Construction** | Lazy, on-demand factories, cached as singletons | You build the object graph explicitly in `main` |
| **When a dependency is missing** | Boot-time `AutoWire::verify()` panic (lists every gap at once) or first-request panic | **Compile error** (`HasComponent<T>` not satisfied) on strict routes; boot check on keyword-less routes |
| **Strictness** | Runtime / boot-time | Compile-time proof via `HasComponent<T>` trait bounds |
| **Per-request cost** | One `TypeId` lookup per injected parameter | One container downcast + static `Arc::clone` (strict)|
| **Multiple containers** | One global graph | One `C` per router; `Router::with_container(C)` mounts only routes for `C` |
| **Adding a component** | Drop an attribute anywhere; `main` never changes | Add a field to `C` and construct it in `main` |
| **Testing / swapping** | `inject!` / `#[prebuilt]` overrides at boot | Pass a different `C` to the router |

## How the Two Blend

They are not isolated silos. `Router::with_container` resolves a keyword-less handler or a `&self` controller by trying the router's typed container first, then falling back to the dynamic `CONTEXT`:

- `container = C` on a route → strict tier: rustc checks `HasComponent<T>` against `C`, dispatch uses the router's container only.
- No `container = C` → flexible tier: container first, dynamic `CONTEXT` second, with boot-time `AutoWire::verify()` covering the whole graph.

So you can prove your core architecture at compile time in World B while still letting plugins, third-party clients, or test doubles arrive through World A. `container = C` is opt-in strictness; omitting it degrades gracefully to runtime resolution instead of forcing you into one paradigm.

## Which to Choose

- **World A** when you want minimal ceremony, lots of independently discovered components, and boot-time fail-fast checks.
- **World B** when you want the compiler to guarantee the dependency graph, explicit control over construction order, and per-router isolation between different `C` types.
- **Both** when a strict core coexists with dynamic or third-party dependencies — the default keyword-less routes bridge them automatically.
