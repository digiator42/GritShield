use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::GritSanitizer;
use serde::{Deserialize, Serialize};

// The role string must match the names used by guards and capabilities exactly.
const USERS: &[(&str, &str, &str)] = &[
    ("ada", "admin123", "Admin"),
    ("mike", "manager123", "Manager"),
    ("olga", "operator123", "Operator"),
    ("audrey", "auditor123", "Auditor"),
    ("vic", "viewer123", "Viewer"),
];

#[derive(GritSanitizer, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResult {
    pub user_id: String,
    pub role: String,
}

pub struct AuthController;

#[controller("/auth")]
impl AuthController {
    #[post("/login")]
    pub async fn login(ctx: RequestContext) -> Response {
        let creds: Credentials = match ctx.json().await {
            Ok(creds) => creds,
            Err(_) => {
                return Response::json(
                    HttpStatus::BadRequest,
                    &serde_json::json!({ "error": "expected a JSON body with username and password" }),
                )
            }
        };

        let found = USERS.iter().find(|u| u.0 == creds.username && u.1 == creds.password);

        let (username, _, role) = match found {
            Some(user) => user,
            // One message for both failures so usernames cannot be enumerated.
            None => {
                return Response::json(
                    HttpStatus::Unauthorized,
                    &serde_json::json!({ "error": "invalid username or password" }),
                );
            }
        };

        ctx.login_user_id(username);
        ctx.set_session_data("role", role);

        Response::json(
            HttpStatus::Ok,
            &LoginResult {
                user_id: username.to_string(),
                role: role.to_string(),
            },
        )
    }

    #[get("/me")]
    pub async fn me(ctx: RequestContext) -> Response {
        let user_id = ctx
            .get_session_data("user_id")
            .unwrap_or_else(|| "unknown".to_string());
        let role = ctx.get_session_data("role");

        Response::json(
            HttpStatus::Ok,
            &serde_json::json!({
                "user_id": user_id,
                "role": role,
                "resolved_role": ctx.get_user_role(),
            }),
        )
    }
}
