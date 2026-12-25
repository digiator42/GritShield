#![no_main]

use gritshield::security::jwt::JwtHandler;
use libfuzzer_sys::fuzz_target;
use std::time::{SystemTime, UNIX_EPOCH};

fuzz_target!(|data: &[u8]| {
    let handler = JwtHandler::new("fuzz-test-secret");
    let token = String::from_utf8_lossy(data).into_owned();
    if let Ok(claims) = handler.verify(&token) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as usize)
            .unwrap_or(0);
        assert!(claims.exp >= now, "verify accepted an expired token");
    }
});
