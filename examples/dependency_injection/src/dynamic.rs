use crate::components::{InvoiceService, PaymentService};
use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::routing::engine::ShieldResult;
use serde_json::json;
use std::sync::Arc;


#[get("/test")]
async fn new_test(payments: Arc<PaymentService>) -> Response {
    Response::ok("Ok")
}

pub struct BillingController;

#[controller("/api/billing")]
impl BillingController {
    // Extra handler parameters are resolved from the DI container.
    #[post("/charge")]
    pub async fn charge(
        ctx: RequestContext,
        payments: Arc<PaymentService>,
    ) -> ShieldResult<Response> {
        let body: serde_json::Value = ctx.json_body().await.unwrap_or(json!({}));
        let amount = body.get("amount_cents").and_then(|v| v.as_i64()).unwrap_or(0);

        match payments.charge(amount) {
            Ok(receipt) => Ok(Response::json(
                HttpStatus::Created,
                &json!({ "receipt": receipt }),
            )),
            Err(reason) => Ok(Response::json(
                HttpStatus::UnprocessableEntity,
                &json!({ "error": reason }),
            )),
        }
    }

    #[get("/invoice/:customer")]
    pub async fn invoice(
        ctx: RequestContext,
        invoices: Arc<InvoiceService>,
    ) -> Response {
        let customer = ctx.param("customer").unwrap_or("anonymous");
        Response::json(
            HttpStatus::Ok,
            &json!({ "document": invoices.render(customer) }),
        )
    }

    #[get("/graph")]
    pub async fn graph() -> Response {
        Response::ok(gritshield::core::ioc::AutoWire::export_mermaid())
    }
}
