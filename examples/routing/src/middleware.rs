use async_trait::async_trait;
use gritshield::http::response::HttpStatus;
use gritshield::middleware::{AfterRequestHook, Middleware, MiddlewareResult};
use gritshield::prelude::*;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub struct RequestIdMiddleware {
    counter: AtomicU64,
}

impl RequestIdMiddleware {
    pub fn new() -> Self {
        Self {
            counter: AtomicU64::new(0),
        }
    }
}

impl Default for RequestIdMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Middleware for RequestIdMiddleware {
    async fn on_request(&self, ctx: &mut RequestContext) -> MiddlewareResult {
        let n = self.counter.fetch_add(1, Ordering::Relaxed) + 1;
        ctx.headers
            .insert("x-request-id".to_string(), vec![format!("req-{n:06}")]);
        // None keeps a session established by an earlier middleware intact.
        MiddlewareResult::Next(None)
    }
}

pub struct HeaderController;

#[controller("/mw")]
impl HeaderController {
    #[get("/echo-request-id")]
    pub async fn echo_request_id(ctx: RequestContext) -> Response {
        let request_id = ctx.header("x-request-id").unwrap_or("no-middleware-ran");
        // A handler-set value suppresses the middleware's copy of the same name.
        Response::json(
            HttpStatus::Ok,
            &json!({
                "request_id": request_id,
                "read_via": "ctx.header(\"x-request-id\")",
            }),
        )
        .with_header("X-Request-Id", request_id)
    }
}

pub struct ApiKeyMiddleware {
    expected: String,
    protected_prefix: String,
}

impl ApiKeyMiddleware {
    pub fn new(expected: &str, protected_prefix: &str) -> Self {
        Self {
            expected: expected.to_string(),
            protected_prefix: protected_prefix.to_string(),
        }
    }
}

#[async_trait]
impl Middleware for ApiKeyMiddleware {
    async fn on_request(&self, ctx: &mut RequestContext) -> MiddlewareResult {
        if !ctx.req.path.starts_with(&self.protected_prefix) {
            return MiddlewareResult::Next(None);
        }
        match ctx.header("x-api-key") {
            Some(key) if key == self.expected => MiddlewareResult::Next(None),
            _ => MiddlewareResult::Error(Response::unauthorized(
                &std::collections::HashMap::from([("error", "missing or invalid X-Api-Key")]),
            )),
        }
    }
}

pub struct SecureController;

#[controller("/secure")]
impl SecureController {
    #[get("/report")]
    pub async fn report(ctx: RequestContext) -> Response {
        Response::json(
            HttpStatus::Ok,
            &json!({
                "secret": "only rendered because the middleware let this through",
                "request_id": ctx.header("x-request-id"),
            }),
        )
    }
}

pub struct AuditLogHook;

#[async_trait]
impl AfterRequestHook for AuditLogHook {
    async fn call(&self, ctx: &RequestContext, status: u16, duration: Duration) {
        println!(
            "AUDIT {:?} {} -> {} in {}ms",
            ctx.req.method,
            ctx.req.path,
            status,
            duration.as_millis()
        );
    }
}

pub struct SlowRequestNotifier {
    pub threshold: Duration,
}

#[async_trait]
impl AfterRequestHook for SlowRequestNotifier {
    async fn call(&self, ctx: &RequestContext, status: u16, duration: Duration) {
        if duration >= self.threshold {
            eprintln!(
                "SLOW {:?} {} took {}ms and returned {}",
                ctx.req.method,
                ctx.req.path,
                duration.as_millis(),
                status
            );
        }
    }
}
