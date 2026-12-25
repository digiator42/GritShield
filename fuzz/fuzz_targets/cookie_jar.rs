#![no_main]

use gritshield::http::response::Cookie;
use gritshield::security::cookies::CookieJar;
use libfuzzer_sys::fuzz_target;

const KEY: &str = "fuzz-signing-key";

fuzz_target!(|data: &[u8]| {
    let raw_header = String::from_utf8_lossy(data).into_owned();

    // Exercise the Cookie header parser on arbitrary attacker bytes.
    let jar = CookieJar::new(Some(&raw_header), KEY.to_string());
    let _ = jar.get("session");

    // Round-trip oracle: a signed value must survive emit -> parse -> verify.
    // Values containing ';' or CR/LF are not representable in a raw Cookie
    // header, so those stay in the crash-only domain above.
    let value = raw_header.trim();
    if !value.is_empty()
        && !value.contains(';')
        && !value.chars().any(|c| c == '\r' || c == '\n')
    {
        let mut jar = CookieJar::new(None, KEY.to_string());
        jar.add_signed(Cookie::new("session", value));
        if let Some(cookie) = jar.outgoing.get("session") {
            let header = format!("session={}", cookie.value);
            let jar2 = CookieJar::new(Some(&header), KEY.to_string());
            assert_eq!(
                jar2.get_signed("session").as_deref(),
                Some(value),
                "signed cookie round-trip failed: value={value:?} signed={:?}",
                cookie.value
            );
        }
    }
});
