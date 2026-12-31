use super::*;
use crate::auth::chatgpt::accounts::Tokens;
use crate::auth::chatgpt::authorize::Grant;
use crate::auth::chatgpt::id_token::tests::{jwks as id_jwks, token as id_token_value};
use crate::auth::chatgpt::test_server::TestServer;
use serde_json::json;
use std::collections::HashMap;
use std::fs;

const NOW: i64 = 1790000000;
const CLIENT_ID: &str = "oaiapp_test";
const NONCE: &str = "nonce-test";

const FAKE_ACCESS: &str = "at-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const FAKE_REFRESH: &str = "rt-0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const FAKE_ID_PREFIX: &str = "id-prefix-";

fn token_reply() -> Value {
    json!({
        "access_token": FAKE_ACCESS,
        "refresh_token": FAKE_REFRESH,
        "id_token": FAKE_ID_PREFIX,
        "scope": "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct",
        "expires_in": 3600
    })
}

fn grant() -> Grant {
    Grant { client_id: CLIENT_ID.to_string(), code: "auth-code-xyz".to_string() }
}

fn exchange(subject: Option<&str>) -> Exchange<'static> {
    Exchange { grant: &grant(), verifier: "verifier-xyz", redirect_uri: "http://127.0.0.1:1455/auth/callback", nonce: NONCE, subject }
}

fn success_server() -> (TestServer, TestServer) {
    // token 端點、JWKS 端點。
    let token_server = TestServer::new(vec![(200, token_reply())]).expect("token 伺服器");
    let jwks_server = TestServer::new(vec![(200, id_jwks())]).expect("jwks 伺服器");
    (token_server, jwks_server)
}

fn store_with_other(dir: &tempfile::TempDir) -> Store {
    let store = Store::at(dir.path());
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: "other-cid".to_string(),
                subject: "other-sub".to_string(),
                email: None,
                tokens: None,
            });
            Ok(())
        })
        .expect("寫入其他帳號");
    store
}

fn chatgpt_json(dir: &tempfile::TempDir) -> String {
    fs::read_to_string(dir.path().join(".chatgpt.json")).expect("讀取帳號檔")
}

#[tokio::test(flavor = "multi_thread")]
async fn success_saves_account_and_sets_active() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let account = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .expect("成功");

    assert_eq!(account.client_id, CLIENT_ID);
    assert_eq!(account.subject, "user-test-1");
    assert_eq!(account.email.as_deref(), Some("user@example.com"));
    let tokens = account.tokens.expect("應有 tokens");
    assert_eq!(tokens.access_token, FAKE_ACCESS);
    assert_eq!(tokens.refresh_token, FAKE_REFRESH);
    assert_eq!(tokens.id_token, FAKE_ID_PREFIX);
    assert_eq!(tokens.expires_at, NOW + 3600);
    assert!(tokens.scopes.iter().any(|s| s == "chatgpt.tokens.use.direct"));

    // 使用中。
    let active = store.load().expect("重讀").active().expect("應有使用中");
    assert_eq!(active.client_id, CLIENT_ID);
    assert_eq!(active.subject, "user-test-1");
    // 其他帳號保留，帳號檔多一筆。
    let saved = store.load().expect("重讀");
    assert_eq!(saved.accounts().len(), 2);

    // 表單欄位完全相同（6 個）。
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].path, "/token");
    let form: HashMap<String, String> = reqs[0].form.iter().cloned().collect();
    assert_eq!(form.get("grant_type"), Some(&"authorization_code".to_string()));
    assert_eq!(form.get("client_id"), Some(&CLIENT_ID.to_string()));
    assert_eq!(form.get("code"), Some(&"auth-code-xyz".to_string()));
    assert_eq!(form.get("code_verifier"), Some(&"verifier-xyz".to_string()));
    assert_eq!(form.get("redirect_uri"), Some(&"http://127.0.0.1:1455/auth/callback".to_string()));
    assert_eq!(form.get("resource"), Some(&"https://api.openai.com/v1".to_string()));
    assert_eq!(reqs[0].form.len(), 6);

    // 帳號檔在成功後寫入（與 before 不同，但內容可解析）。
    let after = chatgpt_json(&dir);
    assert_ne!(before, after);
    let _: serde_json::Value = serde_json::from_str(&after).expect("帳號檔應為合法 JSON");
}

#[tokio::test(flavor = "multi_thread")]
async fn nonce_mismatch_is_id_token_error_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &Exchange { nonce: "wrong-nonce", ..exchange(None) },
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::IdToken(_)), "{err:?}");
    // 帳號檔逐位元不變。
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn client_id_mismatch_is_id_token_error_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &Exchange { grant: &Grant { client_id: "other-client".to_string(), code: "c".to_string() }, ..exchange(None) },
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::IdToken(_)), "{err:?}");
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn token_endpoint_400_is_rejected_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(400, json!({"error": "invalid_grant"}))]).expect("伺服器");
    let jwks_server = TestServer::new(vec![(200, id_jwks())]).expect("jwks 伺服器");

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    match err {
        SignInError::Rejected { status, code } => {
            assert_eq!(status, 400);
            assert_eq!(code, Some("invalid_grant".to_string()));
        }
        other => panic!("期待 Rejected，得到 {other:?}"),
    }
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn jwks_500_is_rejected_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(200, token_reply())]).expect("伺服器");
    let jwks_server = TestServer::new(vec![(500, json!({}))]).expect("jwks 伺服器");

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    match err {
        SignInError::Rejected { status, code: _ } => assert_eq!(status, 500),
        other => panic!("期待 Rejected，得到 {other:?}"),
    }
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_refresh_token_is_invalid_response_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(200, json!({"access_token": "at", "id_token": "id"}))]).expect("伺服器");
    let jwks_server = TestServer::new(vec![(200, id_jwks())]).expect("jwks 伺服器");

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::InvalidResponse), "{err:?}");
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn subject_mismatch_is_different_account_and_file_unchanged() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(Some("other-subject")),
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::DifferentAccount), "{err:?}");
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_plan_saves_account_without_token_and_does_not_change_active() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let reply_no_plan = json!({
        "access_token": FAKE_ACCESS,
        "refresh_token": FAKE_REFRESH,
        "id_token": FAKE_ID_PREFIX,
        "scope": "openid profile email",
        "expires_in": 3600
    });
    let token_server = TestServer::new(vec![(200, reply_no_plan)]).expect("伺服器");

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::NoPlan), "{err:?}");

    // 新帳號保存但沒有 token，使用中的帳號不變（仍是 other-cid）。
    let saved = store.load().expect("重讀");
    assert_eq!(saved.accounts().len(), 2);
    let new_acc = saved.accounts().iter().find(|a| a.client_id == CLIENT_ID).expect("新帳號");
    assert!(new_acc.tokens.is_none(), "NoPlan 帳號不應有 token");
    assert_eq!(saved.active().map(|a| a.client_id.as_str()), Some("other-cid"), "使用中不應變");
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn existing_no_plan_account_keeps_token() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_other(&dir);
    // 先附加一筆 same (client_id, subject) 帳號，帶 token。
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: CLIENT_ID.to_string(),
                subject: "user-test-1".to_string(),
                email: Some("user@example.com".to_string()),
                tokens: Some(Tokens {
                    access_token: "old-access".to_string(),
                    refresh_token: "old-refresh".to_string(),
                    id_token: "old-id".to_string(),
                    scopes: vec![],
                    expires_at: NOW,
                    earliest_refresh_at: None,
                }),
            });
            Ok(())
        })
        .expect("寫入既有帳號");
    let before = chatgpt_json(&dir);
    let (token_server, jwks_server) = success_server();

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, SignInError::NoPlan), "{err:?}");
    // 既有同一組帳號的 token 不變。
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn earliest_refresh_at_variants() {
    // 整數。
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    let (token_server, jwks_server) = success_server();
    let mut reply = token_reply();
    reply.as_object_mut().unwrap().insert("earliest_refresh_at".to_string(), json!(NOW + 1000));
    let token_server = TestServer::new(vec![(200, reply)]).expect("伺服器");
    let account = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .expect("成功");
    assert_eq!(account.tokens.expect("tokens").earliest_refresh_at, Some(NOW + 1000));

    // RFC 3339 字串（未來）。
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    let mut reply = token_reply();
    reply.as_object_mut().unwrap().insert("earliest_refresh_at".to_string(), json!("2026-11-25T00:00:00Z"));
    let token_server = TestServer::new(vec![(200, reply)]).expect("伺服器");
    let account = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .expect("成功");
    // 2026-11-25T00:00:00Z < 1790003600 → 取 min。
    assert_eq!(account.tokens.expect("tokens").earliest_refresh_at, Some(1790000000));

    // 無法解析 → None。
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    let mut reply = token_reply();
    reply.as_object_mut().unwrap().insert("earliest_refresh_at".to_string(), json!("not-a-time"));
    let token_server = TestServer::new(vec![(200, reply)]).expect("伺服器");
    let account = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .expect("成功");
    assert_eq!(account.tokens.expect("tokens").earliest_refresh_at, None);

    // 缺少 → None（預設 expires_at = now+3600，earliest_refresh_at None）。
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    let (token_server, jwks_server) = success_server();
    let account = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .expect("成功");
    assert_eq!(account.tokens.expect("tokens").earliest_refresh_at, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_do_not_leak_secrets() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    let token_server = TestServer::new(vec![(400, json!({"error": "invalid_grant"}))]).expect("伺服器");
    let jwks_server = TestServer::new(vec![(200, id_jwks())]).expect("jwks 伺服器");

    // 先確認假伺服器真的收到授權碼。
    let _ = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert!(reqs[0].form.iter().any(|(k, v)| k == "code" && v == "auth-code-xyz"), "伺服器應收到授權碼");

    let err = complete(
        &store,
        &Endpoints {
            token: format!("http://{}/token", token_server.addr()),
            revoke: format!("http://{}/revoke", token_server.addr()),
            jwks: format!("http://{}/jwks", jwks_server.addr()),
            retry_delay: std::time::Duration::from_millis(10),
        },
        &exchange(None),
        NOW,
    )
    .await
    .unwrap_err();
    let debug = format!("{err:?}");
    let display = format!("{err}");
    assert!(!debug.contains("auth-code-xyz"), "授權碼洩漏於 Debug：{debug}");
    assert!(!display.contains("auth-code-xyz"), "授權碼洩漏於 Display：{display}");
    assert!(!debug.contains(FAKE_ACCESS), "access_token 洩漏：{debug}");
    assert!(!debug.contains(FAKE_REFRESH), "refresh_token 洩漏：{debug}");
}
