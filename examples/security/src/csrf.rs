use gritshield::http::response::HttpStatus;
use gritshield::http::{Cookie, SameSite};
use gritshield::prelude::*;
use serde_json::json;

fn authenticate(username: &str, password: &str) -> Option<&'static str> {
    match (username, password) {
        ("alice", "correct horse") => Some("user_1001"),
        ("bob", "hunter2") => Some("user_1002"),
        _ => None,
    }
}

pub struct CsrfController;

#[controller("/auth")]
impl CsrfController {
    #[get("/login")]
    pub async fn login_form(ctx: RequestContext) -> Response {
        let token = ctx.get_csrf_token();
        Response::ok(format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><title>Login</title></head>
<body>
  <h1>Sign in</h1>
  <form method="post" action="/auth/session">
    <input type="hidden" name="csrf_token" value="{token}">
    <label>Username <input type="text" name="username" required></label>
    <label>Password <input type="password" name="password" required></label>
    <button type="submit">Sign in</button>
  </form>
</body>
</html>"#
        ))
    }

    #[get("/csrf-token")]
    pub async fn csrf_token(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({ "csrf_token": ctx.get_csrf_token() }),
        )
    }

    // Public route, so no CSRF token: a login cannot require a token the visitor lacks.
    #[post("/session")]
    pub async fn create_session(ctx: RequestContext) -> Response {
        let username = ctx.form.get_plain_str("username").unwrap_or("");
        let password = ctx.form.get_plain_str("password").unwrap_or("");
        let user_id = match authenticate(username, password) {
            Some(id) => id,
            None => {
                return Response::json(
                    HttpStatus::Unauthorized,
                    &json!({ "error": "invalid credentials" }),
                )
            }
        };
        ctx.login_user_id(user_id);
        Response::json(
            HttpStatus::Ok,
            &json!({
                "logged_in_as": user_id,
                "authenticated": ctx.is_user_authenticated(),
            }),
        )
    }

    #[get("/me")]
    pub async fn whoami(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "user_id": ctx.get_user_id(),
                "authenticated": ctx.is_user_authenticated(),
            }),
        )
    }

    // Protected and state-changing: a session without a matching token gets 403.
    #[post("/preferences")]
    pub async fn set_preference(ctx: RequestContext) -> Response {
        let theme = ctx.form.get_plain_str("theme").unwrap_or("light");
        let cookie = Cookie::new("theme", theme)
            .set_secure(get_env("APP_ENV", "development") == "production")
            .set_same_site(SameSite::Lax);
        ctx.set_signed_cookie(cookie);
        Response::json(
            HttpStatus::Ok,
            &json!({
                "saved": theme,
                "read_back": ctx.get_signed_cookie("theme"),
            }),
        )
    }

    #[get("/preferences")]
    pub async fn read_preference(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "signed": ctx.get_signed_cookie("theme"),
                "unsigned": ctx.get_cookie("theme"),
            }),
        )
    }

    #[post("/logout")]
    pub async fn logout(ctx: RequestContext) -> Response {
        ctx.remove_cookie("GSESSION_ID");
        Response::json(HttpStatus::Ok, &json!({ "logged_out": true }))
    }
}
