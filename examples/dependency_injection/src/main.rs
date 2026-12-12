mod components;
mod dynamic;
mod strict;

use components::AppConfig;
use gritshield::core::logger::LogLevel;
use gritshield::inject;
use gritshield::prelude::*;
use std::sync::Arc;

#[launch]
async fn main() {
    // inject! must precede Router::new(): boot hooks resolve it there.
    inject!(
        AppConfig,
        AppConfig {
            currency: "EUR".to_string(),
            max_amount_cents: 100_000,
        }
    );

    let router = Router::new().mount_logger(LogLevel::Info);

    let container = strict::AppContainer {
        db: Arc::new(components::DatabasePool::new()),
        payments: Arc::new(components::PaymentService::new(
            Arc::new(components::DatabasePool::new()),
            AppConfig {
                currency: "EUR".to_string(),
                max_amount_cents: 100_000,
            },
        )),
        config: Arc::new(AppConfig {
            currency: "EUR".to_string(),
            max_amount_cents: 100_000,
        }),
    };

    let router = strict::mount(router, container);

    Shield::build().port("8085").router(router).launch();
}
