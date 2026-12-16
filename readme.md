# GritShield

[![crates.io](https://img.shields.io/crates/v/gritshield.svg)](https://crates.io/crates/gritshield)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

GritShield is an **async-first, security-hardened** web framework for Rust that mitigates the majority of OWASP Top 10 vulnerabilities by design.

---

## Intro

```rust
use gritshield::prelude::*;

#[get("/")]
async fn hello() -> &'static str {
    "Hello, GritShield!"
}

#[launch]
async fn main() {
    Shield::build().launch();
}
```

Run with `cargo run` and open `http://localhost:8080/`.

Group routes under a shared prefix with a controller:

```rust
use gritshield::prelude::*;

pub struct ApiController;

#[controller("/api/v1")]
impl ApiController {
    #[get("/hello")]
    async fn hello() -> &'static str {
        "Hello, GritShield!"
    }
}
```

Now `http://localhost:8080/api/v1/hello` works too.

---

## Features

Each feature below has a minimal snippet. Follow the linked page in the
[macro library docs](https://digiator42.github.io/GritShield/docs/05_macros_library/index.html)
for the full API.

### 🔒 Security-First

Built-in XSS encoding, CSRF tokens, signed sessions/JWT, rate limiting and IP blacklisting.

```rust
use gritshield::prelude::*;
use gritshield::middleware::{AuthMiddleware, IPBlacklistMiddleware, RateLimitMiddleware};
use gritshield::security::rate_limit::RateLimiter;
use std::time::Duration;

// User input is untrusted; encode it before rendering.
let safe = Sanitizer::encode(user_input);

let router = Router::new()
    .add_middleware(AuthMiddleware::new_session(
        vec!["/login".into(), "/register".into()],
        Some("/login"),
    ))
    .add_middleware(RateLimitMiddleware {
        limiter: RateLimiter::new(50, Duration::from_secs(60)),
    })
    .add_middleware(IPBlacklistMiddleware::new(vec!["192.168.1.100"]));
```

Docs: [Security](https://digiator42.github.io/GritShield/docs/03_security/index.html) · [Security filter chains](https://digiator42.github.io/GritShield/docs/03_security/filter_chain.html)

### 🏗️ Spring Boot‑Like DI

Two DI engines. The dynamic container (`#[component]` for constructor injection, `#[derive(GritComponent)]` for field injection) costs one `TypeId` lookup per injected value. The compile-time engine (`GritWire` + `WireContainer`) resolves the graph in `main` with zero runtime overhead. Missing dependencies are caught as early as the model allows:

```rust
use gritshield::prelude::*;
use std::sync::Arc;

pub struct DatabasePool;

#[component]
impl DatabasePool {
    pub fn new() -> Self { Self }
}

#[derive(Clone, GritComponent)]
pub struct UserController {
    pub db: Arc<DatabasePool>,
}

#[controller("/api/users")]
impl UserController {
    #[get("/")]
    async fn list(&self) -> &'static str {
        "users"
    }
}
```
Docs: [Dependency injection macros](https://digiator42.github.io/GritShield/docs/05_macros_library/dependency_injection_macros.html)

### ⚡ Declarative AOP & Interceptors (`#[intercept]`)

Wrap service methods with reusable cross-cutting concerns, and use the shorthand `#[transactional]` for `BEGIN`/`COMMIT`/`ROLLBACK`.

```rust
use gritshield::{intercept, transactional};
use sea_orm::{EntityTrait, Set, DbErr};

impl UserService {
    #[intercept(AuditLogger)] // implements the `Interceptor` trait
    #[transactional]          // queries via `conn()` join the active transaction
    pub async fn create_user(&self, email: String) -> Result<(), DbErr> {
        let conn = self.user_repo.conn();
        user::Entity::insert(user::ActiveModel {
            email: Set(email),
            ..Default::default()
        })
        .exec(&conn)
        .await?;
        Ok(())
    }
}
```

Docs: [Transactional & intercept macros](https://digiator42.github.io/GritShield/docs/05_macros_library/transaction.html)

### 📊 Auto Admin Panel

Full CRUD admin UI with zero frontend code. Annotate a repository and open `/admin/login`.

```rust
use gritshield::prelude::*;

#[derive(GritAdmin)]
#[repository(
    searchable = ["email", "username"],
    grid_columns = ["id", "email", "username", "created_at"],
    read_only = ["id", "created_at"],
)]
pub struct UserRepository {
    pub db: sea_orm::DatabaseConnection,
}
```

Docs: [Admin panel](https://digiator42.github.io/GritShield/docs/06_admin_panel/index.html) · [Query DSL macros](https://digiator42.github.io/GritShield/docs/05_macros_library/query_dsl_macros.html)

### 🔍 JQL Query Explorer

Run SQL-like JOIN queries from the admin panel. Supports SELECT, FROM, JOIN and WHERE.

```sql
SELECT users.username, posts.title
FROM users
JOIN posts ON users.id = posts.user_id
WHERE posts.status = 'published'
```

Docs: [Query Explorer](https://digiator42.github.io/GritShield/docs/06_admin_panel/index.html#query-explorer)

### 📝 OpenAPI/Swagger

Enable the `swagger` feature and routes plus `GritSchema` payloads document themselves at `/admin/docs` and `/admin/docs/openapi.json`.

```rust
use gritshield::prelude::*;
use gritshield::{GritSanitizer, GritSchema};
use serde::{Deserialize, Serialize};

#[derive(GritSchema, GritSanitizer, Serialize, Deserialize)]
pub struct CreateUser {
    pub email: String,
}

#[post("/users", body = CreateUser)]
async fn create_user(ctx: RequestContext) -> Response {
    Response::ok("created")
}
```

Docs: [OpenAPI / Swagger](https://digiator42.github.io/GritShield/docs/04_routing/openapi_swagger.html) · [GritSchema](https://digiator42.github.io/GritShield/docs/05_macros_library/query_dsl_macros.html)

### 🔐 RBAC + Capabilities

Gate routes with a `role` argument, `ctx.require_role(...)` guards, or compile-time capability tokens.

```rust
use gritshield::prelude::*;

#[get("/admin", role = "Admin")]
async fn admin() -> &'static str {
    "admin area"
}

declare_security_caps! {
    ViewAuditLog => [Admin, Auditor],
}

#[get("/logs")]
#[cap(ViewAuditLog)]
async fn logs() -> &'static str {
    "audit log"
}
```

Docs: [RBAC](https://digiator42.github.io/GritShield/docs/03_security/rbac.html) · [Capability RBAC](https://digiator42.github.io/GritShield/docs/03_security/caps.html)

### 🧩 ORM / Query DSL

SeaORM-backed models with JPA-style query methods generated at compile time: `find_by_*`, `_like`, `_between`, `_gt`, count/delete variants, and `with_*` relation loaders. No hand-written repository boilerplate.

```rust
use gritshield::prelude::*;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, GritModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub email: String,
    pub status: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation, GritRelation)]
#[grit(table = "users")]
pub enum Relation {
    #[sea_orm(has_many = "super::post::Entity")]
    Posts,
}

// Generated on the repository:
let active = user_repo.find_by_status("active").await?;
let recent = user_repo.find_by_created_at_gt(since).await?;
let user = user_repo.find_by_id(1).with_posts().await?;
```

Docs: [Query DSL macros](https://digiator42.github.io/GritShield/docs/05_macros_library/query_dsl_macros.html) · [Database](https://digiator42.github.io/GritShield/docs/10_database/index.html)

### 🤖 Native MCP Server

Turn any function into an AI agent tool with `#[mcp_tool]`, `#[mcp_resource]` and `#[mcp_prompt]`; SSE, streamable HTTP and stdio transports are built in, with a kill switch and capability manager at `/admin/mcp`.

```rust
use gritshield::mcp_tool;
use gritshield::routing::engine::RequestContext;
use serde_json::Value;

#[mcp_tool(
    name = "lookup_user",
    service = "UserService",
    schema = r#"{"type":"object","properties":{"user_id":{"type":"string"}},"required":["user_id"]}"#
)]
async fn lookup_user(_ctx: &RequestContext, args: Value) -> Result<Value, String> {
    Ok(args)
}
```

Docs: [MCP server](https://digiator42.github.io/GritShield/docs/12_mcp_server/index.html)


## License

Apache‑2.0
