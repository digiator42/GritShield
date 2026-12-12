use gritshield::core::logger::LogLevel;
use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::GritSanitizer;
use serde::{Deserialize, Serialize};

#[derive(GritSchema, GritSanitizer, Serialize, Deserialize, Debug)]
pub struct CreateUser {
    pub email: String,
    pub name: String,
    pub nickname: Option<String>,
}

pub struct UserController;

#[controller("/api/v1")]
impl UserController {
    #[get("/users")]
    pub async fn list_users(_ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &serde_json::json!([
                { "id": 1, "email": "ada@example.com", "name": "Ada" },
                { "id": 2, "email": "grace@example.com", "name": "Grace" }
            ]),
        )
    }

    #[get("/users/:id")]
    pub async fn get_user(ctx: RequestContext) -> Response {
        let id = ctx.param("id").unwrap_or("0");
        // The segment is untrusted: parse it instead of echoing it raw.
        let id: i64 = match id.parse() {
            Ok(id) => id,
            Err(_) => {
                return Response::json(
                    HttpStatus::BadRequest,
                    &serde_json::json!({ "error": "id must be an integer" }),
                )
            }
        };
        Response::json(
            HttpStatus::Ok,
            &serde_json::json!({ "id": id, "email": "ada@example.com", "name": "Ada" }),
        )
    }

    #[post("/users", body = CreateUser)]
    pub async fn create_user(ctx: RequestContext) -> Response {
        let payload: CreateUser = match ctx.json().await {
            Ok(user) => user,
            // Let the framework handler honour any registered catch handler.
            Err(e) => {
                return gritshield::security::errors::default_framework_error_handler(ctx, e).await;
            }
        };
        Response::json(
            HttpStatus::Created,
            &serde_json::json!({ "id": 3, "email": payload.email, "name": payload.name }),
        )
    }

    #[delete("/users/:id")]
    pub async fn delete_user(ctx: RequestContext) -> Response {
        let id = ctx.param("id").unwrap_or("0");
        Response::ok(format!("deleted {id}"))
    }
}

#[launch]
async fn main() {
    let router = Router::new().mount_logger(LogLevel::Trace);
    Shield::build().port("8083").router(router).launch();
}
