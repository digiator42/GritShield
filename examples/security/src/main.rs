use gritshield::http::response::HttpStatus;
use gritshield::middleware::{
    AuthMiddleware, CorsMiddleware, IPBlacklistMiddleware, RateLimitMiddleware,
};
use gritshield::prelude::*;
use gritshield::security::rate_limit::RateLimiter;
use serde_json::json;
use std::time::Duration;

mod abuse;
mod csrf;
mod xss;

// Public paths skip both the auth redirect and the CSRF guard.
const PUBLIC_PATHS: &[&str] = &[
    "/health",
    "/xss/unsafe",
    "/xss/safe",
    "/xss/over-escaped",
    "/xss/trusted",
    "/xss/url",
    "/xss/profile",
    "/auth/login",
    "/auth/session",
    "/auth/csrf-token",
    "/abuse/ping",
    "/abuse/expensive",
    "/abuse/whoami",
];

#[launch]
async fn main() {
    let mut auth = AuthMiddleware::new_session(
        PUBLIC_PATHS.iter().map(|p| p.to_string()).collect(),
        Some("/auth/login"),
    );
    // CSRF is off by default in session mode; opt in.
    auth.enable_csrf = true;

    let router = Router::new()
        .add_middleware(IPBlacklistMiddleware::new(vec![
            "203.0.113.66",
            "198.51.100.23",
        ]))
        .add_middleware(RateLimitMiddleware {
            limiter: RateLimiter::new(100, Duration::from_secs(60)),
        })
        .add_middleware(CorsMiddleware::new(vec!["http://localhost:5173".to_string()]))
        .add_middleware(auth);

    Shield::build().port("8080").router(router).launch();
}

pub struct HealthController;

#[controller("/")]
impl HealthController {
    #[get("/health")]
    pub async fn health() -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "status": "ok",
                "guides": {
                    "xss": ["/xss/unsafe", "/xss/safe", "/xss/profile"],
                    "csrf": ["/auth/login", "/auth/csrf-token", "/auth/session"],
                    "abuse": ["/abuse/ping", "/abuse/expensive"],
                }
            }),
        )
    }
}
