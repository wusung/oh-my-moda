use super::*;
use crate::auth::chatgpt::accounts::{Account, Store, Tokens};
use crate::auth::chatgpt::endpoints::Endpoints;
use crate::auth::chatgpt::test_server::TestServer;
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::time::Duration;

const NOW: i64 = 1790000000;
const CLIENT_ID: &str = "oaiapp_test";
const SUBJECT: &str = "user-test-1";

fn expired_tokens() -> Tokens {
    Tokens {
        access_token: "old-access".to_string(),
        refresh_token: "old-refresh".to_string(),
        id_token: "old-id".to_string(),
        scopes: vec!["openid".to_string(), "chatgpt.tokens.use.direct".to_string()],
        expires_at: NOW - 100,
        earliest_refresh_at: None,
    }
}

fn valid_tokens() -> Tokens {
    Tokens {
        access_token: "valid-access".to_string(),
        refresh_token: "valid-refresh".to_string(),
        id_token: "valid-id".to_string(),
        scopes: vec!["openid".to_string()],
        expires_at: NOW + 3600,
        earliest_refresh_at: None,
    }
}

fn store_with_active(dir: &tempfile::TempDir, tokens: Tokens) -> Store {
    let store = Store::at(dir.path());
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: CLIENT_ID.to_string(),
                subject: SUBJECT.to_string(),
                email: Some("user@example.com".to_string()),
                tokens: Some(tokens),
            });
            Ok(())
        })
        .expect("寫入帳號");
    store
}

fn refresh_reply() -> Value {
    json!({
        "access_token": "new-access",
        "refresh_token": "new-refresh",
        "id_token": "new-id",
        "scope": "openid profile email",
        "expires_in": 3600
    })
}

fn chatgpt_json(dir: &tempfile::TempDir) -> String {
    fs::read_to_string(dir.path().join(".chatgpt.json")).expect("讀取帳號檔")
}

fn endpoints(token_server: &TestServer, jwks_server: &TestServer) -> Endpoints {
    Endpoints {
        token: format!("http://{}/token", token_server.addr()),
        revoke: format!("http://{}/revoke", token_server.addr()),
        jwks: format!("http://{}/jwks", jwks_server.addr()),
        retry_delay: Duration::from_millis(10),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn success_returns_new_tokens_and_updates_store() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(200, refresh_reply())]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let tokens = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .expect("成功");

    assert_eq!(tokens.access_token, "new-access");
    assert_eq!(tokens.refresh_token, "new-refresh");
    assert_eq!(tokens.id_token, "old-id"); // id_token 保留舊的
    assert_eq!(tokens.expires_at, NOW + 3600);
    assert!(tokens.scopes.iter().any(|s| s == "chatgpt.tokens.use.direct"));

    // 帳號檔已更新（與 before 不同）。
    let after = chatgpt_json(&dir);
    assert_ne!(before, after);
    let saved = store.load().expect("重讀");
    let active = saved.active().expect("應有使用中");
    let updated = active.tokens.clone().expect("應有 tokens");
    assert_eq!(updated.access_token, "new-access");
    assert_eq!(updated.refresh_token, "new-refresh");
    assert_eq!(updated.id_token, "old-id");

    // 只發送 1 個請求到 token 端點。
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].path, "/token");
    let form: HashMap<String, String> = reqs[0].form.iter().cloned().collect();
    assert_eq!(form.get("grant_type"), Some(&"refresh_token".to_string()));
    assert_eq!(form.get("refresh_token"), Some(&"old-refresh".to_string()));
    assert_eq!(form.get("client_id"), Some(&CLIENT_ID.to_string()));
    assert_eq!(form.get("resource"), Some(&"https://api.openai.com/v1".to_string()));
    assert_eq!(reqs[0].form.len(), 4); // 不含 scope
}

#[tokio::test(flavor = "multi_thread")]
async fn not_signed_in_when_no_active_account() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());

    let err = usable(&store, &Endpoints::official(), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::NotSignedIn), "{err:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn not_signed_in_when_no_tokens() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: CLIENT_ID.to_string(),
                subject: SUBJECT.to_string(),
                email: None,
                tokens: None,
            });
            Ok(())
        })
        .expect("寫入帳號");

    let err = usable(&store, &Endpoints::official(), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::NotSignedIn), "{err:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn unexpired_returns_existing_without_refresh() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, valid_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let tokens = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .expect("成功");

    assert_eq!(tokens.access_token, "valid-access");
    assert_eq!(tokens.refresh_token, "valid-refresh");

    // 不應該發送任何請求，帳號檔不變。
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 0);
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_grant_clears_tokens_and_sign_in_again() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(400, json!({"error": "invalid_grant"}))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::SignInAgain), "{err:?}");

    // token 已清除，帳號保留。
    let saved = store.load().expect("重讀");
    let active = saved.active().expect("應有使用中");
    assert!(active.tokens.is_none(), "token 應被清除");
    assert_eq!(active.client_id, CLIENT_ID);
    assert_eq!(active.subject, SUBJECT);

    // 帳號檔已變更（token 清除）。
    assert_ne!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_request_invalid_token_also_sign_in_again() {
    for code in ["invalid_request", "invalid_token", "unauthorized_client", "unsupported_grant_type", "invalid_scope"] {
        let dir = tempfile::tempdir().expect("暫存目錄");
        let store = store_with_active(&dir, expired_tokens());
        let token_server = TestServer::new(vec![(400, json!({"error": code}))]).await.expect("伺服器");
        let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

        let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
            .await
            .unwrap_err();
        assert!(matches!(err, RefreshError::SignInAgain), "code={code}: {err:?}");

        let saved = store.load().expect("重讀");
        assert!(saved.active().expect("應有使用中").tokens.is_none(), "code={code}: token 應被清除");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn invalid_client_keeps_creds() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(400, json!({"error": "invalid_client"}))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::Temporary(_)), "{err:?}");

    // 權杖保留（過期，所以 Temporary）。
    let saved = store.load().expect("重讀");
    let active = saved.active().expect("應有使用中");
    assert!(active.tokens.is_some(), "token 應保留");
    assert_eq!(chatgpt_json(&dir), before); // 檔案不變
}

#[tokio::test(flavor = "multi_thread")]
async fn keep_creds_on_503_when_expired() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(503, json!({}))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::Temporary(_)), "{err:?}");

    // 權杖保留，檔案不變。
    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_some());
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn keep_creds_on_connection_error_when_expired() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    // 沒有伺服器監聽 → 連線錯誤。
    let endpoints = Endpoints {
        token: "http://127.0.0.1:1/token".to_string(),
        revoke: "http://127.0.0.1:1/revoke".to_string(),
        jwks: "http://127.0.0.1:1/jwks".to_string(),
        retry_delay: Duration::from_millis(1),
    };

    let err = usable(&store, &endpoints, NOW).await.unwrap_err();
    assert!(matches!(err, RefreshError::Temporary(_)), "{err:?}");

    // 權杖保留，檔案不變。
    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_some());
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn http_200_without_access_token_keeps_creds() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![(200, json!({"refresh_token": "new-refresh"}))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .unwrap_err();
    assert!(matches!(err, RefreshError::Temporary(_)), "{err:?}");

    // 權杖保留，檔案不變。
    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_some());
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn scope_kept_when_not_returned() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let token_server = TestServer::new(vec![(200, json!({
        "access_token": "new-access",
        "refresh_token": "new-refresh",
        "expires_in": 3600
    }))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let tokens = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .expect("成功");

    // scope 未回傳，保留舊的。
    assert!(tokens.scopes.iter().any(|s| s == "chatgpt.tokens.use.direct"));
    assert!(tokens.scopes.iter().any(|s| s == "openid"));
}

#[tokio::test(flavor = "multi_thread")]
async fn concurrency_two_stores_one_request() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store1 = store_with_active(&dir, expired_tokens());
    let store2 = Store::at(dir.path()); // 同一目錄，另一個 Store
    let token_server = TestServer::new(vec![(200, refresh_reply())]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");
    let eps = endpoints(&token_server, &jwks_server);

    // 兩個 Store 同時呼叫 usable。
    let (r1, r2) = tokio::join!(
        usable(&store1, &eps, NOW),
        usable(&store2, &eps, NOW),
    );

    let t1 = r1.expect("store1 成功");
    let t2 = r2.expect("store2 成功");
    // 兩者都應拿到相同的新權杖。
    assert_eq!(t1.access_token, t2.access_token);
    assert_eq!(t1.access_token, "new-access");
    assert_eq!(t1.refresh_token, t2.refresh_token);

    // 只應該發送 1 個請求（session lock 序列化）。
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn earliest_refresh_at_not_yet_reached_returns_existing() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let mut tokens = expired_tokens();
    tokens.earliest_refresh_at = Some(NOW + 3600); // 未來才可換
    let store = store_with_active(&dir, tokens);
    let before = chatgpt_json(&dir);
    let token_server = TestServer::new(vec![]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let tokens = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .expect("成功");

    assert_eq!(tokens.access_token, "old-access");
    // 不應該發送任何請求。
    let reqs = token_server.requests().await;
    assert_eq!(reqs.len(), 0);
    assert_eq!(chatgpt_json(&dir), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn display_does_not_leak_tokens() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir, expired_tokens());
    let token_server = TestServer::new(vec![(400, json!({"error": "invalid_grant"}))]).await.expect("伺服器");
    let jwks_server = TestServer::new(vec![]).await.expect("jwks 伺服器");

    let err = usable(&store, &endpoints(&token_server, &jwks_server), NOW)
        .await
        .unwrap_err();
    let display = format!("{err}");
    let debug = format!("{err:?}");
    assert!(!display.contains("old-refresh"), "refresh_token 洩漏於 Display：{display}");
    assert!(!debug.contains("old-refresh"), "refresh_token 洩漏於 Debug：{debug}");
    assert!(!display.contains("old-access"), "access_token 洩漏於 Display：{display}");
    assert!(!debug.contains("old-access"), "access_token 洩漏於 Debug：{debug}");
}
