#![no_main]

use gritshield::http::request::{percent_decode, sanitize_path};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let s = String::from_utf8_lossy(data).into_owned();

    let decoded = percent_decode(&s);
    let sanitized = sanitize_path(&s);
    let _ = sanitize_path(&decoded);

    // Canonicalization must be idempotent: a path the server already
    // canonicalized must not change meaning on a second pass.
    assert_eq!(
        sanitize_path(&sanitized),
        sanitized,
        "sanitize_path not idempotent for {s:?}"
    );
});
