use super::*;
use crate::auth::chatgpt::accounts::{Account, Store, Tokens};
use crate::auth::chatgpt::endpoints::Endpoints;
use crate::auth::chatgpt::test_server::TestServer;
use std::time::Duration;

const NOW: i64 = 1790000000;
const CLIENT_ID: &str = "oaiapp_test";
const SUBJECT: &str = "user-test-1";

fn tokens() -> Tokens {
    Tokens {
        access_token: "at".to_string(),
        refresh_token: "rt".to_string(),
        id_token: "id".to_string(),
        scopes: vec!["openid".to_string()],
        expires_at: NOW + 3600,
        earliest_refresh_at: None,
    }
}

fn store_with_active(dir: &tempfile::TempDir) -> Store {
    let store = Store::at(dir.path());
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: CLIENT_ID.to_string(),
                subject: SUBJECT.to_string(),
                email: Some("user@example.com".to_string()),
                tokens: Some(tokens()),
            });
            Ok(())
        })
        .expect("寫入帳號");
    store
}

fn endpoints(token_server: &TestServer) -> Endpoints {
    Endpoints {
        token: format!("http://{}/token", token_server.addr()),
        revoke: format!("http://{}/revoke", token_server.addr()),
        jwks: format!("http://{}/jwks", token_server.addr()),
        retry_delay: Duration::from_millis(1),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn revoked_clears_tokens_keeps_account() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir);
    let before = std::fs::read_to_string(dir.path().join(".chatgpt.json")).expect("讀取");
    let server = TestServer::new(vec![(200, serde_json::json!({}))]).await.expect("伺服器");

    let result = sign_out(&store, &endpoints(&server)).await;
    assert!(matches!(result, SignOut::Revoked), "{result:?}");

    // token 清除，帳號保留。
    let saved = store.load().expect("重讀");
    let active = saved.active().expect("應有使用中");
    assert!(active.tokens.is_none(), "token 應被清除");
    assert_eq!(active.client_id, CLIENT_ID);
    assert_eq!(active.subject, SUBJECT);

    // 帳號檔已變更。
    let after = std::fs::read_to_string(dir.path().join(".chatgpt.json")).expect("讀取");
    assert_ne!(before, after);

    // 表單欄位正確。
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].path, "/revoke");
    let form: std::collections::HashMap<String, String> = reqs[0].form.iter().cloned().collect();
    assert_eq!(form.get("token"), Some(&"rt".to_string()));
    assert_eq!(form.get("token_type_hint"), Some(&"refresh_token".to_string()));
    assert_eq!(form.get("client_id"), Some(&CLIENT_ID.to_string()));
    assert_eq!(reqs[0].form.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn non_2xx_unconfirmed_clears_tokens() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir);
    let server = TestServer::new(vec![(400, serde_json::json!({"error": "invalid_token"}))])
        .await
        .expect("伺服器");

    let result = sign_out(&store, &endpoints(&server)).await;
    assert!(matches!(result, SignOut::Unconfirmed), "{result:?}");

    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn already_signed_out_when_no_active() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());

    let result = sign_out(&store, &Endpoints::official()).await;
    assert!(matches!(result, SignOut::AlreadySignedOut), "{result:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn already_signed_out_when_no_tokens() {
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

    let result = sign_out(&store, &Endpoints::official()).await;
    assert!(matches!(result, SignOut::AlreadySignedOut), "{result:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn retry_on_5xx_then_revoked() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir);
    // 第一次 503，第二次 200。
    let server = TestServer::new(vec![(503, serde_json::json!({})), (200, serde_json::json!({}))])
        .await
        .expect("伺服器");

    let result = sign_out(&store, &endpoints(&server)).await;
    assert!(matches!(result, SignOut::Revoked), "{result:?}");

    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_none());

    // 應該發送 2 個請求。
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn retry_on_connection_error_then_revoked() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir);
    // 沒有伺服器監聽第一個 URL，第二個則正常。
    let good = TestServer::new(vec![(200, serde_json::json!({}))]).await.expect("伺服器");
    let endpoints = Endpoints {
        token: "http://127.0.0.1:1/token".to_string(),
        revoke: format!("http://{}/revoke", good.addr()),
        jwks: format!("http://{}/jwks", good.addr()),
        retry_delay: Duration::from_millis(1),
    };

    let result = sign_out(&store, &endpoints).await;
    assert!(matches!(result, SignOut::Revoked), "{result:?}");

    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn max_retries_exhausted_unconfirmed() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = store_with_active(&dir);
    // 所有回覆都是 503，超過 MAX_RETRIES 次。
    let server = TestServer::new(vec![(503, serde_json::json!({})); 10])
        .await
        .expect("伺服器");

    let result = sign_out(&store, &endpoints(&server)).await;
    assert!(matches!(result, SignOut::Unconfirmed), "{result:?}");

    // token 仍被清除。
    let saved = store.load().expect("重讀");
    assert!(saved.active().expect("應有使用中").tokens.is_none());

    // 應該發送 MAX_RETRIES 個請求。
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn host_id_kept_after_sign_out() {
    let dir = tempfile::tempdir().expect("暫存目錄");
    let store = Store::at(dir.path());
    // 先生成 host_id。
    let host_id = store.host_id().expect("產生 host_id");
    store
        .update(|saved| {
            saved.sign_in(Account {
                client_id: CLIENT_ID.to_string(),
                subject: SUBJECT.to_string(),
                email: None,
                tokens: Some(tokens()),
            });
            Ok(())
        })
        .expect("寫入帳號");

    let server = TestServer::new(vec![(200, serde_json::json!({}))]).await.expect("伺服器");
    let result = sign_out(&store, &endpoints(&server)).await;
    assert!(matches!(result, SignOut::Revoked));

    // host_id 應保留。
    let after_host_id = store.host_id().expect("讀取 host_id");
    assert_eq!(after_host_id, host_id);
}
