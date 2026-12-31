use super::*;
use crate::auth::chatgpt::accounts::Tokens;
use crate::auth::chatgpt::id_token::tests::{jwks, token};
use crate::auth::chatgpt::test_server::{file, signed_in, TestServer, CLIENT, NOW, SUBJECT};
use serde_json::{json, Value};

const CODE: &str = "AUTH-CODE-1c9e44";
const VERIFIER: &str = "VERIFIER-aa07d2";
const NEW_ACCESS: &str = "NEW-ACCESS-0be1";
const NEW_REFRESH: &str = "NEW-REFRESH-6d2f";
const REDIRECT: &str = "http://127.0.0.1:1455/auth/callback";

fn answer() -> Value {
    json!({"access_token": NEW_ACCESS, "refresh_token": NEW_REFRESH, "id_token": token("valid"),
        "scope": format!("openid {PLAN_SCOPE}"), "expires_in": 3600})
}

fn without(key: &str) -> Value {
    let mut body = answer();
    body.as_object_mut().unwrap().remove(key);
    body
}

fn other() -> Account {
    let tokens = Tokens {
        access_token: "OTHER-ACCESS".to_string(),
        refresh_token: "OTHER-REFRESH".to_string(),
        id_token: "OTHER-ID".to_string(),
        scopes: vec![PLAN_SCOPE.to_string()],
        expires_at: NOW + 3600,
        earliest_refresh_at: None,
    };
    Account { client_id: "oaiapp_other".to_string(), subject: "user-other".to_string(), email: None, tokens: Some(tokens) }
}

async fn server(tokens: (u16, Value), keys: (u16, Value)) -> TestServer {
    TestServer::start(&[("/token", &[tokens]), ("/jwks", &[keys])]).await
}

async fn sign_in(store: &Store, server: &TestServer, client_id: &str, nonce: &str, subject: Option<&str>) -> Result<Account, SignInError> {
    let grant = Grant { client_id: client_id.to_string(), code: CODE.to_string() };
    let exchange = Exchange { grant: &grant, verifier: VERIFIER, redirect_uri: REDIRECT, nonce, subject };
    complete(store, &server.endpoints(), &exchange, NOW).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_verified_account_is_saved_and_used() {
    for subject in [None, Some(SUBJECT)] {
        let (_dir, store) = signed_in(other());
        let server = server((200, answer()), (200, jwks())).await;
        let account = sign_in(&store, &server, CLIENT, "nonce-test", subject).await.unwrap();
        let tokens = Tokens {
            access_token: NEW_ACCESS.to_string(),
            refresh_token: NEW_REFRESH.to_string(),
            id_token: token("valid"),
            scopes: vec!["openid".to_string(), PLAN_SCOPE.to_string()],
            expires_at: NOW + 3600,
            earliest_refresh_at: None,
        };
        let email = Some("user@example.com".to_string());
        let expected = Account { client_id: CLIENT.to_string(), subject: SUBJECT.to_string(), email, tokens: Some(tokens) };
        assert!(account == expected, "{account:?}");
        let saved = store.load().unwrap();
        assert!(saved.active() == Some(&expected) && saved.accounts().contains(&other()));

        let requests = server.requests();
        let mut form = [
            ("grant_type", "authorization_code"),
            ("client_id", CLIENT),
            ("code", CODE),
            ("code_verifier", VERIFIER),
            ("redirect_uri", REDIRECT),
            ("resource", "https://api.openai.com/v1"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()));
        form.sort();
        assert_eq!(requests[0].form, form);
        let lines: Vec<&str> = requests.iter().map(|r| r.line.as_str()).collect();
        assert_eq!(lines, ["POST /token", "GET /jwks"]);
    }
}

/// 任何一步失敗都不改帳號檔；錯誤不含授權碼與 token。
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_sign_in_changes_nothing() {
    let ok = || (200, answer());
    let keys = || (200, jwks());
    let refused = (400, json!({"error": "invalid_grant", "error_description": NEW_ACCESS}));
    let rows: Vec<(&str, (u16, Value), (u16, Value), [&str; 2], Option<&str>)> = vec![
        ("IdToken(InvalidNonce)", ok(), keys(), [CLIENT, "nonce-other"], None),
        ("IdToken(InvalidAudience)", ok(), keys(), ["oaiapp_wrong", "nonce-test"], None),
        ("DifferentAccount", ok(), keys(), [CLIENT, "nonce-test"], Some("user-test-2")),
        ("Rejected { status: 400, code: Some(\"invalid_grant\") }", refused, keys(), [CLIENT, "nonce-test"], None),
        ("Rejected { status: 500, code: None }", ok(), (500, json!({})), [CLIENT, "nonce-test"], None),
        ("InvalidResponse", (200, without("access_token")), keys(), [CLIENT, "nonce-test"], None),
        ("InvalidResponse", (200, without("refresh_token")), keys(), [CLIENT, "nonce-test"], None),
        ("InvalidResponse", (200, without("id_token")), keys(), [CLIENT, "nonce-test"], None),
    ];
    for (expected, tokens, keys, [client_id, nonce], subject) in rows {
        let (dir, store) = signed_in(other());
        let before = file(&dir);
        let server = server(tokens, keys).await;
        let error = sign_in(&store, &server, client_id, nonce, subject).await.unwrap_err();
        assert_eq!(format!("{error:?}"), expected);
        assert_eq!(file(&dir), before, "{expected}");
        let sent = &server.requests()[0].form;
        assert!(sent.iter().any(|(_, v)| v == CODE) && sent.iter().any(|(_, v)| v == VERIFIER));
        let shown = format!("{error:?} {error}");
        for secret in [CODE, VERIFIER, NEW_ACCESS, NEW_REFRESH] {
            assert!(!shown.contains(secret), "{expected}：{shown}");
        }
    }
}

/// 沒有同意訂閱額度：記住新的身分，但不使用它，也不動已登入的同一個帳號。
#[tokio::test(flavor = "multi_thread")]
async fn without_the_plan_only_a_new_identity_is_remembered() {
    let mut body = answer();
    body["scope"] = json!("openid profile");
    for body in [body, without("scope")] {
        let server = server((200, body), (200, jwks())).await;
        let (_dir, store) = signed_in(other());
        assert!(matches!(sign_in(&store, &server, CLIENT, "nonce-test", None).await, Err(SignInError::NoPlan)));
        let saved = store.load().unwrap();
        let new = saved.accounts().iter().find(|a| a.client_id == CLIENT).unwrap();
        assert!(new.subject == SUBJECT && new.tokens.is_none(), "{new:?}");
        assert!(saved.active() == Some(&other()));

        let mut known = other();
        (known.client_id, known.subject) = (CLIENT.to_string(), SUBJECT.to_string());
        let (dir, store) = signed_in(known);
        let before = file(&dir);
        assert!(matches!(sign_in(&store, &server, CLIENT, "nonce-test", None).await, Err(SignInError::NoPlan)));
        assert_eq!(file(&dir), before);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unreachable_server_is_reported() {
    let (dir, store) = signed_in(other());
    let before = file(&dir);
    let grant = Grant { client_id: CLIENT.to_string(), code: CODE.to_string() };
    let exchange = Exchange { grant: &grant, verifier: VERIFIER, redirect_uri: REDIRECT, nonce: "nonce-test", subject: None };
    let error = complete(&store, &Endpoints::at("http://127.0.0.1:1"), &exchange, NOW).await.unwrap_err();
    assert!(matches!(error, SignInError::Unreachable(_)), "{error:?}");
    assert!(!format!("{error:?} {error}").contains(CODE));
    assert_eq!(file(&dir), before);
}
