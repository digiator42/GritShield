mod prompts;
mod resources;
mod tools;

use gritshield::core::logger::LogLevel;
use gritshield::database::db::{DbConfig, DbManager};
use gritshield::prelude::*;

#[get("/health")]
pub async fn health() -> Response {
    Response::ok("ok".to_string())
}

#[launch]
async fn main() {
    let shared_db = DbManager::connect(DbConfig::default()).await.unwrap();

    let router = Router::new()
        .mount_logger(LogLevel::Debug)
        .mount_db(shared_db);

    Shield::build().port("8080").router(router).launch();
}
