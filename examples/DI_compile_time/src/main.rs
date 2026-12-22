use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::{GritWire, WireContainer};

#[derive(Clone)]
pub struct DatabasePool {
    pub url: String,
}

impl DatabasePool {
    pub async fn connect(url: &str) -> Result<Self, String> {
        Ok(Self { url: url.to_string() })
    }

    pub fn query(&self, sql: &str) -> String {
        format!("[{}] {}", self.url, sql)
    }
}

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

#[derive(Clone, GritWire)]
pub struct OrderRepository {
    pub db: Arc<DatabasePool>,
}

impl OrderRepository {
    pub fn new(db: Arc<DatabasePool>) -> Self {
        Self { db }
    }

    pub fn find(&self, id: u64) -> String {
        self.db.query(&format!("SELECT * FROM orders WHERE id = {}", id))
    }
}

#[derive(Clone, GritWire)]
pub struct OrderService {
    pub repo: Arc<OrderRepository>,
    pub config: AppConfig,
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

#[derive(Clone, WireContainer)]
pub struct AppContainer {
    pub db: Arc<DatabasePool>,
    pub config: Arc<AppConfig>,
    pub repo: Arc<OrderRepository>,
    pub service: Arc<OrderService>,
}

#[get("/health", container = AppContainer)]
async fn health(config: AppConfig) -> Response {
    Response::json(HttpStatus::Ok, &format!("{} is healthy", config.app_name))
}

#[derive(Clone, GritWire)]
pub struct OrderController {
    pub config: AppConfig,
}

#[controller("/api", container = AppContainer)]
impl OrderController {
    #[get("/orders/:id")]
    async fn get_order(&self, ctx: RequestContext, service: Arc<OrderService>) -> Response {
        let id = ctx
            .param("id")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        Response::json(
            HttpStatus::Ok,
            &format!("[{}] {}", self.config.app_name, service.checkout(id)),
        )
    }
}

#[get("/new")]
async fn new_route(service: Arc<OrderService>) -> Response {
    Response::ok(service.checkout(0))
}

#[launch]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Arc::new(DatabasePool::connect("postgres://localhost/orders").await?);
    let config = Arc::new(AppConfig::from_env());
    let repo = Arc::new(OrderRepository::new(db.clone()));
    let service = Arc::new(OrderService::new(repo.clone(), (*config).clone()));

    Arc::new(AppContainer {
        db,
        config,
        repo,
        service,
    })
    .set_global();

    Shield::build().port("8095").launch();
    Ok(())
}
