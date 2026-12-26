use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use serde_json::json;

#[get("/")]
pub async fn home() -> Response {
    Response::json(
        HttpStatus::Ok,
        &json!({
            "service": "routing example",
            "try": [
                "/api/ping",
                "/api/users/42",
                "/api/users/42/posts/7",
                "/api/users/profile",
                "/api/items",
                "/api/search?q=rust&tag=a&tag=b",
                "/static/hello.txt",
                "/static/nested/deep.txt",
            ]
        }),
    )
}

#[get("/manual")]
pub async fn manual() -> Response {
    Response::json(HttpStatus::Ok, &json!({ "registered": "by hand" }))
}

pub struct ApiController;

// Prefixes are concatenated, so sub-paths need their own leading slash.
#[controller("/api")]
impl ApiController {
    #[get("/ping")]
    pub async fn ping() -> Response {
        Response::json(HttpStatus::Ok, &json!({ "pong": true }))
    }

    // `:id` captures one segment; values arrive unescaped deliberately.
    #[get("/users/:id")]
    pub async fn user_by_id(ctx: RequestContext) -> Response {
        let id = ctx.param("id").unwrap_or("missing");
        Response::json(
            HttpStatus::Ok,
            &json!({ "id": id, "is_untrusted_type": ctx.params.contains_key("id") }),
        )
    }

    #[get("/users/:id/posts/:post_id")]
    pub async fn post_by_id(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "user_id": ctx.param("id"),
                "post_id": ctx.param("post_id"),
            }),
        )
    }

    // Exact child wins over `:id` regardless of declaration order.
    #[get("/users/profile")]
    pub async fn user_profile() -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "matched": "exact route, not the :id parameter" }),
        )
    }

    #[get("/search")]
    pub async fn search(ctx: RequestContext) -> Response {
        let tags: Vec<&str> = ctx
            .query_all("tag")
            .map(|values| values.iter().map(|t| t.as_str()).collect())
            .unwrap_or_default();
        Response::json(
            HttpStatus::Ok,
            &json!({
                "q": ctx.query_param("q"),
                "tags": tags,
                "path_had_no_parameters": ctx.params.is_empty(),
            }),
        )
    }
}

// One path node holds all verbs; a missing verb answers 405, not 404.
pub struct ItemController;

#[controller("/api/items")]
impl ItemController {
    #[get("/")]
    pub async fn list() -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "items": ["hammer", "spanner"], "count": 2 }),
        )
    }

    #[post("/")]
    pub async fn create(ctx: RequestContext) -> Response {
        let name = ctx.form.get_plain_str("name").unwrap_or("unnamed");
        Response::json(
            HttpStatus::Created,
            &json!({ "created": name, "id": "generated-server-side" }),
        )
    }

    #[put("/:id")]
    pub async fn replace(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "verb": "PUT", "replaced": ctx.param("id"), "note": "full replace" }),
        )
    }

    #[patch("/:id")]
    pub async fn update(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "verb": "PATCH", "updated": ctx.param("id"), "note": "partial update" }),
        )
    }

    #[delete("/:id")]
    pub async fn remove(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "verb": "DELETE", "removed": ctx.param("id") }),
        )
    }
}

// Trailing `**` is the catch-all: zero or more segments. The remainder is
// captured for you — read it back with `ctx.catch_all()` (no manual
// prefix-stripping). Files live under ./static/ relative to where the
// example is run from.
#[get("/static/**")]
pub async fn wildcard_catch_all(ctx: RequestContext) -> Response {
    match ctx.catch_all() {
        Some(rest) if !rest.is_empty() => {
            Response::static_file(&format!("static/{rest}"))
        }
        _ => Response::json(
            HttpStatus::Ok,
            &json!({
                "captured": ctx.catch_all(),
                "segments_matched": ctx.catch_all_segments().len(),
                "note": "catch-all: try /static/hello.txt or /static/nested/deep.txt",
            }),
        ),
    }
}
