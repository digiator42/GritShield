//! Regression tests for the Tier-2 fuzz targets in `fuzz/fuzz_targets/`
//! (router_differential, response_headers, path_canon) and the
//! TemplateEngine traversal fix.

use gritshield::futures::future::FutureExt;
use gritshield::http::request::{percent_decode, sanitize_path, HttpMethod};
use gritshield::http::response::{Cookie, Response};
use gritshield::routing::engine::{RequestContext, Router, RoutingResult};
use gritshield::routing::matcher::PathPattern;
use gritshield::routing::templates::TemplateEngine;
use gritshield::security::xss::Sanitizer;

fn ok_handler(_ctx: RequestContext) -> std::future::Ready<Response> {
    std::future::ready(Response::ok(Sanitizer::trust("ok")))
}

fn is_found(router: &Router, method: &HttpMethod, path: &str) -> bool {
    matches!(
        router.match_route(method, path),
        RoutingResult::Found(_, _, _)
    )
}

#[test]
fn trie_catch_all_matches_path_pattern_semantics() {
    let router = Router::new().route((
        "/api/**",
        HttpMethod::GET,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));

    assert!(is_found(&router, &HttpMethod::GET, "/api"));
    assert!(is_found(&router, &HttpMethod::GET, "/api/x"));
    assert!(is_found(&router, &HttpMethod::GET, "/api/x/y/z"));
    assert!(!is_found(&router, &HttpMethod::GET, "/apix"));
    assert!(PathPattern::new("/api/**").matches("/api"));
    assert!(PathPattern::new("/api/**").matches("/api/x/y"));

    // The remainder is captured under "*" (see ctx.catch_all()).
    match router.match_route(&HttpMethod::GET, "/api/x/y/z") {
        RoutingResult::Found(_, _, params) => {
            assert_eq!(params.get("*").unwrap().as_str(), "x/y/z");
        }
        _ => panic!("expected catch-all match"),
    }
    match router.match_route(&HttpMethod::GET, "/api") {
        RoutingResult::Found(_, _, params) => {
            assert_eq!(params.get("*").unwrap().as_str(), "");
        }
        _ => panic!("expected zero-segment catch-all match"),
    }
}

#[test]
fn ctx_catch_all_helpers_read_captured_remainder() {
    let router = Router::new()
        .route((
            "/static/**",
            HttpMethod::GET,
            move |ctx: RequestContext| ok_handler(ctx).boxed(),
        ))
        .route((
            "/users/:id",
            HttpMethod::GET,
            move |ctx: RequestContext| ok_handler(ctx).boxed(),
        ));

    let mut ctx = RequestContext::new();
    match router.match_route(&HttpMethod::GET, "/static/css/app.css") {
        RoutingResult::Found(_, _, params) => ctx.params = params,
        _ => panic!("expected catch-all match"),
    }
    assert_eq!(ctx.catch_all(), Some("css/app.css"));
    assert_eq!(ctx.catch_all_segments(), ["css", "app.css"]);

    let mut ctx = RequestContext::new();
    match router.match_route(&HttpMethod::GET, "/static") {
        RoutingResult::Found(_, _, params) => ctx.params = params,
        _ => panic!("expected zero-segment catch-all match"),
    }
    assert_eq!(ctx.catch_all(), Some(""));
    assert!(ctx.catch_all_segments().is_empty());

    // Non-catch-all routes report no remainder.
    let mut ctx = RequestContext::new();
    match router.match_route(&HttpMethod::GET, "/users/42") {
        RoutingResult::Found(_, _, params) => ctx.params = params,
        _ => panic!("expected param match"),
    }
    assert_eq!(ctx.catch_all(), None);
    assert!(ctx.catch_all_segments().is_empty());
}

#[test]
fn trie_colon_star_alias_and_named_param() {
    // Bare trailing ":*" is a catch-all alias (PathPattern agrees).
    let router = Router::new().route((
        "/docs/:*",
        HttpMethod::GET,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));
    assert!(is_found(&router, &HttpMethod::GET, "/docs/a/b/c"));
    assert!(PathPattern::new("/docs/:*").matches("/docs/a/b/c"));

    // ":file" is an ordinary single-segment named parameter.
    let router = Router::new().route((
        "/static/:file",
        HttpMethod::GET,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));
    match router.match_route(&HttpMethod::GET, "/static/logo.png") {
        RoutingResult::Found(_, _, params) => {
            assert_eq!(params.get("file").unwrap().as_str(), "logo.png");
        }
        _ => panic!("expected /static/:file to match one segment"),
    }
    assert!(!is_found(&router, &HttpMethod::GET, "/static/a/b"));
    assert!(PathPattern::new("/static/:file").matches("/static/logo.png"));
    assert!(!PathPattern::new("/static/:file").matches("/static/a/b"));
}

#[test]
#[should_panic(expected = "':*name' is not supported")]
fn trie_rejects_named_star_param() {
    // ":*path" was removed: it meant a parameter literally named "*path",
    // confusing next to "/**". Use "/**" or ":path" instead.
    let _router = Router::new().route((
        "/static/:*path",
        HttpMethod::GET,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));
}

#[test]
#[should_panic(expected = "':*name' is not supported")]
fn path_pattern_rejects_named_star_param() {
    let _ = PathPattern::new("/static/:*path");
}

#[test]
#[should_panic(expected = "':*name' is not supported")]
fn path_pattern_rejects_non_trailing_bare_colon_star() {
    // Bare ":*" is only valid as the trailing catch-all alias.
    let _ = PathPattern::new("/a/:*/b");
}

#[test]
fn trie_wildcard_matches_exactly_one_segment() {
    let router = Router::new().route((
        "/files/*",
        HttpMethod::GET,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));
    assert!(is_found(&router, &HttpMethod::GET, "/files/logo.png"));
    assert!(!is_found(&router, &HttpMethod::GET, "/files/a/b"));
    assert!(!is_found(&router, &HttpMethod::GET, "/files"));
}

#[test]
fn trie_backtracks_from_dead_literal_branch_to_param() {
    // Regression (fuzz artifact): /a/dashboard must reach /:tenant/dashboard
    // even though the literal `a` branch exists and dead-ends.
    let router = Router::new()
        .route((
            "/a/b/c",
            HttpMethod::GET,
            move |ctx: RequestContext| ok_handler(ctx).boxed(),
        ))
        .route((
            "/:tenant/dashboard",
            HttpMethod::GET,
            move |ctx: RequestContext| ok_handler(ctx).boxed(),
        ));

    match router.match_route(&HttpMethod::GET, "/a/dashboard") {
        RoutingResult::Found(_, _, params) => {
            assert_eq!(params.get("tenant").unwrap().as_str(), "a");
        }
        _ => panic!("expected backtracking to /:tenant/dashboard"),
    }
    // Untouched literal routing still works.
    assert!(is_found(&router, &HttpMethod::GET, "/a/b/c"));
}

#[test]
fn trie_method_not_allowed_is_preserved() {
    let router = Router::new().route((
        "/only-post",
        HttpMethod::POST,
        move |ctx: RequestContext| ok_handler(ctx).boxed(),
    ));
    assert!(matches!(
        router.match_route(&HttpMethod::GET, "/only-post"),
        RoutingResult::MethodNotAllowed
    ));
}

#[test]
fn response_drops_crlf_header_and_cookie_injection() {
    let resp = Response::new(200, Sanitizer::trust("body"))
        .with_header("X-Test", "ok\r\nX-Injected: pwned")
        .with_cookie(Cookie::new("session", "v; Domain=evil.example"));
    let text = String::from_utf8_lossy(&resp.to_bytes(b"body", "text/html")).into_owned();
    let head = text.split("\r\n\r\n").next().unwrap();
    assert!(!head.contains("X-Injected"), "head: {head:?}");
    assert!(!head.contains("evil.example"), "head: {head:?}");
    // The clean parts still emit.
    assert!(head.contains("HTTP/1.1 200"));
}

#[test]
fn redirect_body_encodes_location_markup() {
    let resp = Response::redirect(302, "x\"><script>alert(1)</script>");
    let (body, _) = resp.resolve();
    let text = String::from_utf8_lossy(&body).into_owned();
    assert!(!text.contains("<script>"), "body: {text:?}");
    assert!(text.contains("&lt;script&gt;"), "body: {text:?}");
}

#[test]
fn template_name_with_dotdot_never_resolves() {
    let out = TemplateEngine::get("../secret");
    assert_eq!(out, "<h1>Template '../secret' Not Found</h1>");
    let out = TemplateEngine::get("a/../../secret");
    assert!(out.contains("Not Found"), "out: {out:?}");
}

#[test]
fn path_canonicalization_spot_checks() {
    assert_eq!(percent_decode("%2e%2e%2f"), "../");
    assert_eq!(percent_decode("a+b%20c"), "a b c");
    assert_eq!(sanitize_path("/a//b/./c"), "/a/b/c");
    assert_eq!(sanitize_path("/users/../admin"), "/admin");
    // Idempotent on canonical output.
    let once = sanitize_path("/a//b/../c");
    assert_eq!(sanitize_path(&once), once);
}
