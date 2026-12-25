#![no_main]

use gritshield::mcp::engine::parse_message;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(req) = parse_message(data) {
        let _ = req.validate_envelope();
        let _ = req.is_notification();
    }
});
