//! Regression tests for crashes / logic bugs found by the Tier-1 fuzz targets
//! in `fuzz/fuzz_targets/` (jql, jwt_verify, cookie_jar, mcp_message, mcp_schema).

use gritshield::database::repository::jql::{CustomQuerySpec, JqlCompiler};
use gritshield::deps::sea_orm::DbBackend;
use gritshield::http::response::Cookie;
use gritshield::security::cookies::CookieJar;
use gritshield::security::jwt::{Claims, JwtHandler};

#[test]
fn jql_valid_query_still_parses_and_compiles() {
    let spec = CustomQuerySpec::parse_from_str(
        "SELECT users.username, posts.title FROM users \
         JOIN posts ON users.id = posts.user_id \
         WHERE posts.status = published",
    )
    .unwrap();
    assert_eq!(spec.base_table, "users");
    assert_eq!(spec.joins.len(), 1);
    assert_eq!(spec.joins[0].left_on, ("users".into(), "id".into()));
    let _ = JqlCompiler::compile(&spec, DbBackend::Sqlite);
}

#[test]
fn jql_malformed_queries_error_instead_of_panicking() {
    // Each of these used to panic on unchecked token indexing.
    for bad in [
        "SELECT id FROM",
        "SELECT id FROM users WHERE users.id",
        "SELECT id FROM users WHERE",
        "SELECT id FROM users JOIN posts ON id = user_id",
        "SELECT id FROM users JOIN posts ON users.id =",
        "SELECT id FROM users JOIN",
        "SELECT",
        "FROM users SELECT id",
        "",
    ] {
        assert!(
            CustomQuerySpec::parse_from_str(bad).is_err(),
            "expected Err for {bad:?}"
        );
    }
}

#[test]
fn signed_cookie_roundtrips_dotted_values() {
    // Regression: get_signed split at the FIRST '.', so signed values that
    // themselves contained dots could never be verified.
    let mut jar = CookieJar::new(None, "test-key".to_string());
    jar.add_signed(Cookie::new("session", "a.b.c"));
    let signed = jar.outgoing.get("session").unwrap().value.clone();
    let header = format!("session={signed}");
    let jar2 = CookieJar::new(Some(&header), "test-key".to_string());
    assert_eq!(jar2.get_signed("session").as_deref(), Some("a.b.c"));
}

#[test]
fn jwt_tampered_and_expired_tokens_are_rejected() {
    let handler = JwtHandler::new("test-secret");
    let claims = Claims::new("user-1".into(), "user".into(), 3600);
    let token = handler.sign(&claims).unwrap();
    assert!(handler.verify(&token).is_ok());

    // Tampered signature.
    let mut tampered = token.clone();
    let last = tampered.pop().unwrap();
    tampered.push(if last == 'A' { 'B' } else { 'A' });
    assert!(handler.verify(&tampered).is_err());

    // Expired token (correctly signed, exp in the past).
    let expired = Claims {
        sub: "user-1".into(),
        role: "user".into(),
        exp: 1,
    };
    let expired_token = handler.sign(&expired).unwrap();
    assert!(handler.verify(&expired_token).is_err());
}
