use gritshield::{component, prebuilt, GritComponent};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppConfig {
    pub currency: String,
    pub max_amount_cents: i64,
}

#[prebuilt]
fn app_config() -> AppConfig {
    AppConfig {
        currency: "EUR".to_string(),
        max_amount_cents: 100_000,
    }
}

pub struct DatabasePool {
    pub label: String,
}

#[component]
impl DatabasePool {
    pub fn new() -> Self {
        Self {
            label: "in-memory".to_string(),
        }
    }

    pub fn query(&self, sql: &str) -> String {
        format!("[{}] {}", self.label, sql)
    }
}

// Non-Arc parameters are cloned from the container, so AppConfig must be Clone.
pub struct PaymentService {
    db: Arc<DatabasePool>,
    config: AppConfig,
}

#[component]
impl PaymentService {
    pub fn new(db: Arc<DatabasePool>, config: AppConfig) -> Self {
        Self { db, config }
    }

    pub fn charge(&self, amount_cents: i64) -> Result<String, String> {
        if amount_cents > self.config.max_amount_cents {
            return Err(format!(
                "{} exceeds the {} limit",
                amount_cents, self.config.max_amount_cents
            ));
        }
        Ok(format!(
            "charged {} {} via {}",
            amount_cents,
            self.config.currency,
            self.db.query("INSERT INTO charges")
        ))
    }
}

#[derive(Clone, GritComponent)]
pub struct InvoiceService {
    pub db: Arc<DatabasePool>,
    pub config: AppConfig,
}

impl InvoiceService {
    pub fn render(&self, customer: &str) -> String {
        format!(
            "invoice for {} (max {} {})",
            customer, self.config.max_amount_cents, self.config.currency
        )
    }
}
