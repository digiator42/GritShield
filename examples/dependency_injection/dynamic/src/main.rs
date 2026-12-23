mod controllers;
mod components;

use components::AppConfig;
use gritshield::core::logger::LogLevel;
use gritshield::prelude::*;
use std::sync::Arc;

#[launch]
async fn main() {

    println!("{}", gritshield::core::ioc::AutoWire::export_mermaid());

    // Route::new calls boot_di_container to check deps graph on boot
    let router = Router::new().mount_logger(LogLevel::Info);

    Shield::build().port("8085").router(router).launch();
}
