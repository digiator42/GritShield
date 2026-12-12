use gritshield::deps::async_trait;
use gritshield::http::HttpMethod;
use gritshield::prelude::*;
use gritshield::security::jwt::Claims;
use serde_json::json;

const JWT_SECRET: &str = "demo-only-secret-change-me-in-production";
const ADDRESS: &str = "127.0.0.1";
const PORT: &str = "8090";

struct ChainStamp;

#[async_trait]
impl SecurityFilter for ChainStamp {
    fn name(&self) -> &'static str {
        "chain-stamp"
    }

    async fn on_request(&self, _ctx: &mut RequestContext) -> FilterResult {
        FilterResult::Continue
    }

    async fn on_response(&self, _ctx: &RequestContext, res: &mut Response) {
        res.headers
            .push(("x-security-chain".to_string(), "web".to_string()));
    }
}

struct ApiChain;

#[security_chain(name = "api", order = 10)]
impl ApiChain {
    fn build() -> SecurityFilterChain {
        SecurityFilterChain::builder()
            .matching("/api/**")
            .jwt_auth(JwtHandler::new(JWT_SECRET))
            // Public rules skip authorization, not authentication: a malformed token still fails.
            .authorize_public("/api/public/**")
            .authorize(
                RequestMatcher::path_and_method("/api/items", HttpMethod::POST),
                AccessRule::has_role("Admin"),
            )
            .authorize_role("Admin", "/api/admin/**")
            .any_request(AccessRule::authenticated())
            .entry_point(AuthenticationEntryPoint::Bearer)
            .access_denied(AccessDeniedHandler::Forbidden)
            .build()
    }
}

#[security_chain(name = "web", order = 20)]
fn web_chain() -> SecurityFilterChain {
    SecurityFilterChain::builder()
        .matching("/**")
        .session_auth()
        .filter(ChainStamp)
        .csrf_with(|csrf| csrf.ignore_path("/auth/login"))
        .authorize_public("/health")
        .authorize_public("/auth/**")
        .authorize_authenticated("/account/**")
        .authorize_role("Admin", "/admin/**")
        // No catch-all: uncovered paths are denied rather than silently open.
        .entry_point(AuthenticationEntryPoint::redirect("/auth/login"))
        .access_denied(AccessDeniedHandler::Forbidden)
        .build()
}

struct ApiController;

#[controller("/api")]
impl ApiController {
    #[get("/public/ping")]
    pub async fn public_ping(ctx: RequestContext) -> Response {
        Response::json_ok(&json!({
            "pong": true,
            "anonymous": ctx.claims.is_none(),
        }))
    }

    #[get("/me")]
    pub async fn me(ctx: RequestContext) -> Response {
        let claims = ctx.claims.as_ref();
        Response::json_ok(&json!({
            "user_id": claims.map(|c| c.sub.clone()),
            "role": claims.map(|c| c.role.clone()),
            "source": "bearer token",
        }))
    }

    #[get("/admin/panel")]
    pub async fn admin_panel() -> Response {
        Response::json_ok(&json!({
            "area": "api-admin",
            "message": "Admin bearer token accepted",
        }))
    }

    #[get("/items")]
    pub async fn list_items() -> Response {
        Response::json_ok(&json!({ "items": ["alpha", "beta"] }))
    }

    #[post("/items")]
    pub async fn create_item() -> Response {
        Response::json_ok(&json!({ "created": true, "items": ["alpha", "beta", "gamma"] }))
    }
}

struct WebController;

#[controller("/")]
impl WebController {
    #[get("/health")]
    pub async fn health() -> Response {
        Response::json_ok(&json!({ "status": "ok" }))
    }

    #[post("/auth/login")]
    pub async fn login(ctx: RequestContext) -> Response {
        ctx.login_user_id("ada");
        ctx.set_session_data("role", "Admin");
        Response::json_ok(&json!({
            "logged_in": true,
            "user_id": ctx.get_user_id(),
            "role": ctx.get_user_role(),
        }))
    }

    #[get("/auth/session")]
    pub async fn session(ctx: RequestContext) -> Response {
        Response::json_ok(&json!({
            "authenticated": ctx.is_user_authenticated(),
            "user_id": ctx.get_user_id(),
            "role": ctx.get_user_role(),
            "csrf_token": ctx.get_csrf_token(),
        }))
    }

    #[get("/account/me")]
    pub async fn account_me(ctx: RequestContext) -> Response {
        Response::json_ok(&json!({
            "user_id": ctx.get_user_id(),
            "role": ctx.get_user_role(),
            "source": "session cookie",
        }))
    }

    #[post("/account/update")]
    pub async fn account_update(ctx: RequestContext) -> Response {
        Response::json_ok(&json!({
            "updated": true,
            "user_id": ctx.get_user_id(),
            "csrf": "verified",
        }))
    }

    #[get("/admin/dashboard")]
    pub async fn admin_dashboard(ctx: RequestContext) -> Response {
        Response::json_ok(&json!({
            "area": "admin",
            "user_id": ctx.get_user_id(),
            "message": "only Admins get this far",
        }))
    }
}

#[launch]
async fn main() {
    let tokens = JwtHandler::new(JWT_SECRET);
    let admin_token = tokens
        .sign(&Claims::new("ada".to_string(), "Admin".to_string(), 3600))
        .expect("demo Admin token");
    let user_token = tokens
        .sign(&Claims::new("bob".to_string(), "User".to_string(), 3600))
        .expect("demo User token");

    println!("GritShield security filter chain example");
    println!("  http://{ADDRESS}:{PORT}/health");
    println!("Admin bearer token: {admin_token}");
    println!("User bearer token:  {user_token}");

    Shield::build()
        .host(ADDRESS)
        .port(PORT)
        .router(Router::new())
        .launch();
}
