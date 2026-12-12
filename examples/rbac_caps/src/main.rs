mod api;
mod auth;
mod security;

use gritshield::http::response::HttpStatus;
use gritshield::middleware::AuthMiddleware;
use gritshield::prelude::*;
use serde_json::json;

const PUBLIC_PATHS: &[&str] = &["/", "/api/ping", "/auth/login"];

pub struct IndexController;

#[controller("")]
impl IndexController {
    #[get("/")]
    pub async fn index() -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "service": "rbac_caps",
                "users": {
                    "ada": "Admin", "mike": "Manager", "olga": "Operator",
                    "audrey": "Auditor", "vic": "Viewer",
                },
                "passwords": "the username with 123 appended",
                "endpoints": {
                    "public": ["GET /api/ping"],
                    "role attribute": ["GET /api/reports (Auditor)"],
                    "inline guard": ["GET /api/team/roster (Manager)"],
                    "capabilities": [
                        "GET /api/logs (ViewAuditLog: Admin, Manager, Auditor)",
                        "POST /api/refunds (ManageBilling | RefundOrder: Admin, Manager, Operator)",
                        "DELETE /api/accounts/:id (DeleteAccount: Admin)",
                    ],
                },
            }),
        )
    }
}

#[launch]
async fn main() {
    let auth = AuthMiddleware::new_session(
        PUBLIC_PATHS.iter().map(|p| p.to_string()).collect(),
        None,
    );

    let router = Router::new()
        .add_role_inheritance("Admin", vec!["Manager", "Operator", "Auditor"])
        .add_role_inheritance("Manager", vec!["Viewer"])
        .add_middleware(auth);

    Shield::build().port("8084").router(router).launch();
}
