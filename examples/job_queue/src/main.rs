mod activity;
mod api;
mod events;
mod jobs;

use gritshield::core::logger::LogLevel;
use gritshield::prelude::*;

#[launch]
async fn main() {
    activity::record("boot", "job queue example starting");

    let router = Router::new().mount_logger(LogLevel::Info);

    Shield::build().port("8086").router(router).launch();
}
