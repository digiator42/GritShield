use std::sync::Arc;
use gritshield::prelude::*;
use gritshield::routing::engine::Router;
use gritshield::{GritWire, WireContainer};

// ─────────────────────────────────────────────────────────────
// 1. Third-party / external dependencies (built manually in main)
// ─────────────────────────────────────────────────────────────

/// Stand-in for a database pool. In a real app this would be
/// `sqlx::PgPool` or similar.
#[derive(Clone)]
pub struct DatabasePool {
    pub url: String,
}

impl DatabasePool {
    pub async fn connect(url: &str) -> Result<Self, String> {
        // pretend to connect
        Ok(Self { url: url.to_string() })
    }

    pub fn query(&self, sql: &str) -> String {
        format!("[{}] {}", self.url, sql)
    }
}

/// Stand-in for an app config loaded from env.
#[derive(Clone)]
pub struct AppConfig {
    pub app_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            app_name: std::env::var("APP_NAME").unwrap_or_else(|_| "gritshield-demo".into()),
        }
    }
}

// ─────────────────────────────────────────────────────────────
// 2. Business components — normal structs, no DI attributes.
//    They are wired by the container via `HasComponent<T>`.
// ─────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct OrderRepository {
    pub db: Arc<DatabasePool>,
}

impl OrderRepository {
    /// Regular constructor; NOT used by the container directly.
    /// `wire()` clones the fields out of the container instead.
    // pub fn new(db: Arc<DatabasePool>) -> Self {
    //     Self { db }
    // }

    pub fn find(&self, id: u64) -> String {
        self.db.query(&format!("SELECT * FROM orders WHERE id = {}", id))
    }
}

#[derive(Clone)]
pub struct OrderService {
    pub repo: Arc<OrderRepository>,
    pub config: AppConfig,   // plain type: cloned out of Arc<AppConfig>
}

impl OrderService {
    pub fn new(repo: Arc<OrderRepository>, config: AppConfig) -> Self {
        Self { repo, config }
    }

    pub fn checkout(&self, id: u64) -> String {
        format!(
            "[{}] checking out order {} -> {}",
            self.config.app_name,
            id,
            self.repo.find(id)
        )
    }
}

// ─────────────────────────────────────────────────────────────
// 3. Strict container — the compile-time DI graph.
//    Every field MUST be `Arc<T>`. Missing a dependency here
//    means `OrderService::wire(&AppContainer::get_global())`
//    fails to compile.
// ─────────────────────────────────────────────────────────────

#[derive(Clone, WireContainer)]
pub struct AppContainer {
    pub db: Arc<DatabasePool>,
    pub config: Arc<AppConfig>,
    pub repo: Arc<OrderRepository>,
    pub service: Arc<OrderService>,
}

// ─────────────────────────────────────────────────────────────
// 4. Controller — Paradigm B via `container = AppContainer`.
//    Routes are declared with the same `#[get]` / `#[post]`
//    attributes Paradigm A already uses. No `routes(...)` list
//    on the struct, no `.route(...)` in main.
// ─────────────────────────────────────────────────────────────

#[derive(Clone, GritWire)]
pub struct OrderController {
    pub service: Arc<OrderService>,
    pub config: AppConfig, // plain field: cloned from Arc<AppConfig> in the container
}

#[controller("/api", container = AppContainer)]
impl OrderController {
    #[get("/orders/{id}")]
    pub async fn get_order(&self, ctx: RequestContext) -> Response {
        // Path params are available on ctx; pretend we parsed `id`.
        let id = ctx
            .param("id")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        let body = self.service.checkout(id);
        Response::ok(body)
    }

    #[get("/health")]
    pub async fn health(&self, _ctx: RequestContext) -> Response {
        Response::ok(format!("{} is healthy", self.config.app_name))
    }
}

// ─────────────────────────────────────────────────────────────
// 5. main — build the container once, register it globally,
//    then `Router::new()` picks up all `AutoRoute` entries.
// ─────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Build the leaf dependencies.
    let db = Arc::new(DatabasePool::connect("postgres://localhost/orders").await?);
    let config = Arc::new(AppConfig::from_env());

    // Build the derived ones using the same `Arc`s.
    // (These are the "manual" steps; everything above `OrderController`
    // is still statically verified by `wire()`.)
    let repo = Arc::new(OrderRepository::new(db.clone()));
    let service = Arc::new(OrderService::new(repo.clone(), (*config).clone()));

    // Assemble the strict container.
    let container = Arc::new(AppContainer {
        db,
        config,
        repo,
        service,
    });

    // Register globally — MUST happen before `Router::new()`.
    // `get_global()` is called lazily inside each route wrapper.
    AppContainer::set_global(container);

    // Router::new() → register_auto_routes()
    let router = Router::new();

    Shield::build().port("8095").router(router).launch();
    Ok(())
}