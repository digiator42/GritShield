use crate::components::{AppConfig, DatabasePool, PaymentService};
use gritshield::deps::futures::future::FutureExt;
use gritshield::http::response::HttpStatus;
use gritshield::http::request::HttpMethod;
use gritshield::prelude::*;
use gritshield::routing::engine::RequestContext;
use gritshield::{GritWire, WireContainer};
use serde_json::json;
use std::sync::Arc;

// Container fields must be Arc<T>: HasComponent returns Arc<T> by cloning the field.
#[derive(Clone, WireContainer)]
pub struct AppContainer {
    pub db: Arc<DatabasePool>,
    pub payments: Arc<PaymentService>,
    pub config: Arc<AppConfig>,
}

#[derive(GritWire)]
pub struct CheckoutController {
    pub payments: Arc<PaymentService>,
    pub config: AppConfig,
}

impl CheckoutController {
    pub fn describe(&self) -> String {
        format!(
            "checkout wired at compile time, ceiling {} {}",
            self.config.max_amount_cents, self.config.currency
        )
    }

    pub async fn refund(&self, amount_cents: i64) -> Response {
        match self.payments.charge(amount_cents) {
            Ok(receipt) => Response::json(HttpStatus::Created, &json!({ "refunded": receipt })),
            Err(reason) => {
                Response::json(HttpStatus::UnprocessableEntity, &json!({ "error": reason }))
            }
        }
    }
}

// Manual routes: these closures capture the one wired controller instance.
pub fn mount(router: Router, container: AppContainer) -> Router {
    let checkout = CheckoutController::wire(&container);

    let info = checkout.clone();
    let refunds = checkout.clone();
    router
        .route((
            "/api/strict/info",
            HttpMethod::GET,
            move |_ctx: RequestContext| {
                let info = info.clone();
                async move { Response::ok(info.describe()) }.boxed()
            },
        ))
        .route((
            "/api/strict/refund",
            HttpMethod::POST,
            move |ctx: RequestContext| {
                let refunds = refunds.clone();
                async move {
                    let body: serde_json::Value =
                        ctx.json_body().await.unwrap_or(serde_json::json!({}));
                    let amount = body.get("amount_cents").and_then(|v| v.as_i64()).unwrap_or(0);
                    refunds.refund(amount).await
                }
                .boxed()
            },
        ))
}
