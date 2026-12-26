#![no_main]

use gritshield::deps::futures::future::FutureExt;
use gritshield::http::request::{percent_decode, sanitize_path, HttpMethod};
use gritshield::http::response::Response;
use gritshield::routing::engine::{RequestContext, Router, RoutingResult};
use gritshield::routing::matcher::PathPattern;
use gritshield::security::xss::Sanitizer;
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

/// Patterns in both matchers: the router trie (dispatch) and `PathPattern`
/// (security filters). They must agree on every canonical path.
const PATTERNS: &[&str] = &[
    "/",
    "/users",
    "/users/:id",
    "/users/:id/posts/:pid",
    "/files/*",
    "/api/**",
    "/api/:*",
    "/static/:file",
    "/a/**/b",
    "/:tenant/dashboard",
];

fn router() -> &'static Router {
    static ROUTER: OnceLock<Router> = OnceLock::new();
    ROUTER.get_or_init(|| {
        let mut r = Router::new();
        for p in PATTERNS {
            r = r.route((
                *p,
                HttpMethod::GET,
                move |_ctx: RequestContext| async move {
                    Response::ok(Sanitizer::trust("ok"))
                }
                .boxed(),
            ));
        }
        r
    })
}

fuzz_target!(|data: &[u8]| {
    let raw = String::from_utf8_lossy(data).into_owned();
    // Mirror the server pipeline: percent-decode, then canonicalize.
    let path = sanitize_path(&percent_decode(&raw));

    let router_found = matches!(
        router().match_route(&HttpMethod::GET, &path),
        RoutingResult::Found(_, _, _)
    );
    let pattern_found = PATTERNS
        .iter()
        .any(|p| PathPattern::new(*p).matches(&path));

    assert_eq!(
        router_found, pattern_found,
        "matcher divergence for path={path:?} (from raw={raw:?})"
    );
});
