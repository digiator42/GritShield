use gritshield::prelude::*;
use std::time::Duration;

mod basics;
mod errors;
mod middleware;

use middleware::{ApiKeyMiddleware, AuditLogHook, RequestIdMiddleware, SlowRequestNotifier};

#[launch]
async fn main() {
    let router = Router::new()
        .add_middleware(RequestIdMiddleware::new())
        .add_middleware(ApiKeyMiddleware::new("dev-key", "/secure"))
        .add_after_hook(AuditLogHook)
        .add_after_hook(SlowRequestNotifier {
            threshold: Duration::from_millis(250),
        });

    router.debug_dump_tree();

    Shield::build().port("8081").router(router).launch();
}
