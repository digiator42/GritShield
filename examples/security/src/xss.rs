use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use gritshield::GritSanitizer;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Deserialize, Serialize, GritSanitizer)]
pub struct ProfilePayload {
    #[clean(trim, lowercase)]
    pub email: String,

    #[clean(trim, html_escape)]
    pub display_name: String,

    #[clean(url_decode)]
    pub tagline: String,

    #[clean(nested)]
    pub address: Address,

    pub age: u8,
}

#[derive(Debug, Deserialize, Serialize, GritSanitizer)]
pub struct Address {
    #[clean(trim, uppercase)]
    pub country: String,
}

pub struct XssController;

#[controller("/xss")]
impl XssController {
    #[get("/unsafe")]
    pub async fn render_unsafe(ctx: RequestContext) -> Response {
        let name = ctx.query_param("name").unwrap_or("world");
        // WRONG: attacker-controlled value goes out as live markup.
        Response::ok(format!("<h1>Hello, {name}</h1>"))
    }

    #[get("/safe")]
    pub async fn render_safe(ctx: RequestContext) -> Response {
        let name = ctx.query_param("name").unwrap_or("world");
        // Encode the value only; our own markup stays markup.
        let safe_name = Sanitizer::encode(name);
        Response::ok(format!("<h1>Hello, {safe_name}</h1>"))
    }

    #[get("/over-escaped")]
    pub async fn render_over_escaped(ctx: RequestContext) -> Response {
        let name = ctx.query_param("name").unwrap_or("world");
        // Encoding the whole document escapes our markup too.
        Response::ok(Sanitizer::encode(&format!("<h1>Hello, {name}</h1>")))
    }

    #[get("/trusted")]
    pub async fn render_trusted(ctx: RequestContext) -> Response {
        let heading = Sanitizer::trust("<h1>This markup is ours, so it is trusted</h1>");
        Response::ok(format!("{heading}<p>Query was: {}</p>", ctx.req.uri))
    }

    #[post("/profile")]
    pub async fn clean_profile(ctx: RequestContext) -> Response {
        let payload = match ctx.json::<ProfilePayload>().await {
            Ok(parsed) => parsed,
            Err(err) => {
                return Response::json(
                    HttpStatus::BadRequest,
                    &json!({ "error": format!("{err:?}") }),
                )
            }
        };
        Response::json(
            HttpStatus::Ok,
            &json!({ "cleaned": payload, "note": "compare with the raw payload you sent" }),
        )
    }

    #[get("/url")]
    pub async fn url_context(ctx: RequestContext) -> Response {
        let raw = ctx.query_param("q").unwrap_or("rust & cargo");
        Response::json(
            HttpStatus::Ok,
            &json!({
                "raw": raw,
                "url_encoded": Sanitizer::url_encode(raw),
                "html_encoded_wrong_here": Sanitizer::encode(raw).to_string(),
            }),
        )
    }
}
