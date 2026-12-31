use super::*;
use crate::auth::chatgpt::test_server::TestServer;
use serde_json::json;

#[test]
fn official_addresses_are_fixed() {
    let official = Endpoints::official();
    assert_eq!(official.token, "https://auth.openai.com/api/accounts/oauth/token");
    assert_eq!(official.revoke, "https://auth.openai.com/api/accounts/oauth/revoke");
    assert_eq!(official.jwks, "https://auth.openai.com/.well-known/jwks.json");
}

#[test]
fn error_code_accepts_only_plain_codes() {
    let rows = [
        (json!({"error": "invalid_grant"}), Some("invalid_grant")),
        (json!({"error": {"code": "token_expired", "message": "x"}}), Some("token_expired")),
        (json!({"error": "a".repeat(64)}), Some(&*"a".repeat(64))),
        (json!({"error": "a".repeat(65)}), None),
        (json!({"error": "two words"}), None),
        (json!({"error": "a\u{1b}[2J"}), None),
        (json!({"error": ""}), None),
        (json!({"error": {"message": "x"}}), None),
        (json!({"detail": "x"}), None),
        (Value::Null, None),
    ];
    for (body, expected) in rows {
        let reply = Reply { status: 400, body: body.clone() };
        assert_eq!(reply.error_code().as_deref(), expected, "{body}");
    }
}

/// 表單含授權碼與 token，轉址時不可送到別處。
#[tokio::test(flavor = "multi_thread")]
async fn redirects_are_not_followed() {
    let target = TestServer::start(&[("/token", &[(200, json!({}))]), ("/jwks", &[(200, json!({}))])]).await;
    let to = |path: &str| json!({"location": format!("{}{path}", target.endpoints().token.trim_end_matches("/token"))});
    let server = TestServer::start(&[("/token", &[(307, to("/token"))]), ("/jwks", &[(302, to("/jwks"))])]).await;
    let endpoints = server.endpoints();
    assert_eq!(post_form(&endpoints.token, &[("code", "c")]).await.ok().unwrap().status, 307);
    assert_eq!(get(&endpoints.jwks).await.ok().unwrap().status, 302);
    assert_eq!((server.requests().len(), target.requests().len()), (2, 0));
    // 對照：轉址目標本身可以連線。
    assert_eq!(get(&target.endpoints().jwks).await.ok().unwrap().status, 200);
}

#[test]
fn expiry_and_earliest_refresh_are_read() {
    let read = |extra: Value| {
        let mut body = json!({"access_token": "a", "refresh_token": "r", "id_token": "i"});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let tokens = Reply { status: 200, body }.tokens(None, 1000).unwrap();
        (tokens.expires_at, tokens.earliest_refresh_at)
    };
    assert_eq!(read(json!({"expires_in": 100, "earliest_refresh_at": 1050})), (1100, Some(1050)));
    assert_eq!(read(json!({"expires_in": 100, "earliest_refresh_at": "1970-01-01T00:17:30Z"})), (1100, Some(1050)));
    assert_eq!(read(json!({"expires_in": 100, "earliest_refresh_at": 9999})), (1100, Some(1100)));
    assert_eq!(read(json!({"expires_in": 100, "earliest_refresh_at": "soon"})), (1100, None));
    for expires_in in [json!({}), json!({"expires_in": 0}), json!({"expires_in": "100"})] {
        assert_eq!(read(expires_in), (4600, None));
    }
}
