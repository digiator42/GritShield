use gritshield::catch;
use gritshield::http::response::HttpStatus;
use gritshield::prelude::*;
use serde_json::json;

#[catch(status = 404)]
pub async fn not_found(ctx: RequestContext) -> Response {
    Response::json(
        HttpStatus::NotFound,
        &json!({
            "error": "no route matched",
            "path": ctx.req.path,
            "method": format!("{:?}", ctx.req.method),
            "hint": "GET / lists the registered routes",
        }),
    )
}

#[catch(status = 405)]
pub async fn method_not_allowed(ctx: RequestContext) -> Response {
    Response::json(
        HttpStatus::MethodNotAllowed,
        &json!({
            "error": "wrong verb",
            "path": ctx.req.path,
            "method": format!("{:?}", ctx.req.method),
            "allowed": ["PUT", "PATCH", "DELETE"],
        }),
    )
    // A catch handler replaces the whole response, so RFC 9110's Allow is ours.
    .with_header("Allow", "PUT, PATCH, DELETE")
}
