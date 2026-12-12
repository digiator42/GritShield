mod models;
mod repositories;

use gritshield::core::logger::LogLevel;
use gritshield::database::db::{ensure_internal_audit_log_table, DbConfig, DbManager};
use gritshield::prelude::*;

use sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

const CREATE_PRODUCTS: &str = r#"
CREATE TABLE IF NOT EXISTS products (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    sku            TEXT    NOT NULL,
    name           TEXT    NOT NULL,
    price_cents    INTEGER NOT NULL,
    internal_notes TEXT,
    created_at     TEXT    NOT NULL
)
"#;

#[get("/health")]
pub async fn health() -> Response {
    Response::ok("ok".to_string())
}

#[launch]
async fn main() {
    let db = DbManager::connect(DbConfig::default())
        .await
        .expect("failed to connect to the database");

    create_schema(&db).await;
    seed(&db).await;

    let router = Router::new()
        .mount_logger(LogLevel::Info)
        .mount_db(db.clone());

    Shield::build().port("8082").router(router).launch();
}

async fn create_schema(db: &DatabaseConnection) {
    db.execute_unprepared(CREATE_PRODUCTS)
        .await
        .expect("failed to create the products table");

    ensure_internal_audit_log_table(db)
        .await
        .unwrap_or_else(|e| panic!("failed to create the audit_logs table: {e}"));
}

async fn seed(db: &DatabaseConnection) {
    let count_stmt = Statement::from_string(
        db.get_database_backend(),
        "SELECT COUNT(*) AS row_count FROM products".to_string(),
    );
    let existing = db
        .query_one(count_stmt)
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get::<i64>("", "row_count").ok())
        .unwrap_or(0);

    if existing > 0 {
        return;
    }

    db.execute_unprepared(
        r#"INSERT INTO products (sku, name, price_cents, internal_notes, created_at)
           VALUES
             ('BOLT-001', 'Hex bolt M8',      125, 'supplier A, unit price', '2026-01-04 09:00:00'),
             ('NUT-008', 'Hex nut M8',        35, NULL,                     '2026-01-04 09:05:00'),
             ('WSHR-22','Flat washer M8',     18, 'bulk rate applies',       '2026-01-05 14:30:00'),
             ('SCR-104','Wood screw 4x40',     22, NULL,                     '2026-01-06 08:15:00')
        "#,
    )
    .await
    .expect("failed to seed products");
}
