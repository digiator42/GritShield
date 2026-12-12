use crate::security::{DeleteAccount, ManageBilling, RefundOrder, ViewAuditLog};
use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::routing::engine::ShieldResult;
use serde_json::json;

pub struct ApiController;

#[controller("/api")]
impl ApiController {
    #[get("/ping")]
    pub async fn ping() -> Response {
        Response::json(HttpStatus::Ok, &json!({ "pong": true }))
    }

    #[get("/reports", role = "Auditor")]
    pub async fn reports(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "access": "granted",
                "by": "role attribute",
                "role": ctx.get_user_role(),
                "reports": ["monthly-revenue", "churn", "uptime"],
            }),
        )
    }

    #[get("/team/roster")]
    pub async fn roster(ctx: RequestContext) -> ShieldResult<Response> {
        ctx.require_role("Manager")?;

        Ok(Response::json(
            HttpStatus::Ok,
            &json!({
                "access": "granted",
                "by": "ctx.require_role",
                "members": ["ada", "mike", "olga"],
            }),
        ))
    }

    #[get("/logs")]
    #[cap(ViewAuditLog)]
    pub async fn audit_logs(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "access": "granted",
                "by": "cap(ViewAuditLog)",
                "role": ctx.get_user_role(),
                "entries": 3,
            }),
        )
    }

    // Multiple capabilities are OR-ed: any one of them admits the caller.
    #[post("/refunds")]
    #[cap(ManageBilling, RefundOrder)]
    pub async fn refund(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Created,
            &json!({
                "access": "granted",
                "by": "cap(ManageBilling, RefundOrder)",
                "role": ctx.get_user_role(),
                "refund_id": "rf_1024",
            }),
        )
    }

    #[delete("/accounts/:id")]
    #[cap(DeleteAccount)]
    pub async fn delete_account(ctx: RequestContext) -> Response {
        let id = ctx.param("id").unwrap_or("?").to_string();
        Response::ok(format!("deleted account {id}"))
    }
}
