#![no_main]

use gritshield::http::response::{Cookie, Response};
use gritshield::security::xss::Sanitizer;
use libfuzzer_sys::fuzz_target;

const ALLOWED_LINE_PREFIXES: &[&str] = &[
    "HTTP/1.1",
    "Content-Type:",
    "Content-Length:",
    "X-Content-Type-Options:",
    "X-Frame-Options:",
    "X-Test:",
    "Set-Cookie:",
    "Location:",
];

/// Every line in the head must be a header this response legitimately emits.
/// An injected CRLF in a value would show up as an extra, unlisted line
/// (whitelist miss and/or a line count above anything we ever emit).
fn assert_head_clean(bytes: &[u8], ctx: &str) {
    let text = String::from_utf8_lossy(bytes);
    let head = text.split("\r\n\r\n").next().unwrap_or("");
    let lines: Vec<&str> = head.lines().collect();
    assert!(
        lines.len() <= 7,
        "{ctx}: too many header lines (injection?): {lines:?}"
    );
    for line in lines {
        assert!(
            ALLOWED_LINE_PREFIXES.iter().any(|p| line.starts_with(p)),
            "{ctx}: unexpected header line {line:?} in head {head:?}"
        );
    }
}

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data).into_owned();

    let resp = Response::new(200, Sanitizer::trust("body"))
        .with_header("X-Test", s.clone())
        .with_cookie(Cookie::new("session", &s));
    assert_head_clean(&resp.to_bytes(b"body", "text/html"), "to_bytes");
    assert_head_clean(
        &resp.to_stream_head_bytes("text/event-stream"),
        "stream_head",
    );

    let redirect = Response::redirect(302, &s);
    let redirect_bytes = redirect.to_bytes(b"", "text/html");
    assert_head_clean(&redirect_bytes, "redirect");

    // The redirect body (after the header block) must never echo raw markup.
    if s.contains('<') {
        let text = String::from_utf8_lossy(&redirect_bytes).into_owned();
        let body = text.split_once("\r\n\r\n").map(|(_, body)| body).unwrap_or("");
        assert!(
            !body.contains(&s),
            "redirect body echoed raw location {s:?}"
        );
    }
});
