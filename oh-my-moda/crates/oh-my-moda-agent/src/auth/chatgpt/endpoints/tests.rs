use super::*;
use crate::auth::chatgpt::test_server::TestServer;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn official_urls_are_fixed() {
    let e = Endpoints::official();
    assert_eq!(e.token, "https://auth.openai.com/api/accounts/oauth/token");
    assert_eq!(e.revoke, "https://auth.openai.com/api/accounts/oauth/revoke");
    assert_eq!(e.jwks, "https://auth.openai.com/.well-known/jwks.json");
    assert_eq!(e.retry_delay, std::time::Duration::from_millis(500));
}

#[tokio::test(flavor = "multi_thread")]
async fn error_code_parses_both_formats() {
    // {"error": "invalid_grant"}
    let r = Reply { status: 400, body: json!({"error": "invalid_grant"}) };
    assert_eq!(r.error_code(), Some("invalid_grant".to_string()));
    // {"error": {"code": "invalid_refresh_token"}}
    let r = Reply {
        status: 400,
        body: json!({"error": {"code": "invalid_refresh_token"}}),
    };
    assert_eq!(r.error_code(), Some("invalid_refresh_token".to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn error_code_rejects_invalid_values() {
    // 過長（65 個字元）。
    let long = "a".repeat(65);
    let r = Reply { status: 400, body: json!({"error": long}) };
    assert_eq!(r.error_code(), None);
    // 含空白。
    let r = Reply { status: 400, body: json!({"error": "invalid grant"}) };
    assert_eq!(r.error_code(), None);
    // 含控制字元。
    let r = Reply {
        status: 400,
        body: json!({"error": "invalid\ngrant"}),
    };
    assert_eq!(r.error_code(), None);
    // 沒有 error。
    let r = Reply { status: 400, body: json!({"description": "x"}) };
    assert_eq!(r.error_code(), None);
    // 空字串。
    let r = Reply { status: 400, body: json!({"error": ""}) };
    assert_eq!(r.error_code(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn post_form_does_not_follow_redirect() {
    let server = TestServer::new(vec![(302, json!({"location": "http://127.0.0.1:1/other"}))])
        .await
        .expect("伺服器綁定");
    let url = format!("http://{}/token", server.addr());
    let reply = post_form(&url, &[("grant_type", "refresh_token")]).await.expect("請求");
    assert_eq!(reply.status, 302, "不跟隨重新導向，回覆狀態應為 302");
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 1, "轉址目標應收到 0 個請求，實際 {} 個", reqs.len());
    assert_eq!(reqs[0].path, "/token");
}

#[tokio::test(flavor = "multi_thread")]
async fn get_does_not_follow_redirect() {
    let server = TestServer::new(vec![(302, json!({}))])
        .await
        .expect("伺服器綁定");
    let url = format!("http://{}/jwks", server.addr());
    let reply = get(&url).await.expect("請求");
    assert_eq!(reply.status, 302);
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].method, "GET");
    assert_eq!(reqs[0].path, "/jwks");
}

#[tokio::test(flavor = "multi_thread")]
async fn post_form_records_form_fields() {
    let server = TestServer::new(vec![(200, json!({"access_token": "at"}))])
        .await
        .expect("伺服器綁定");
    let url = format!("http://{}/token", server.addr());
    let _ = post_form(
        &url,
        &[
            ("grant_type", "authorization_code"),
            ("code", "abc"),
            ("code_verifier", "ver"),
            ("redirect_uri", "http://127.0.0.1:1455/auth/callback"),
            ("client_id", "cid"),
            ("resource", "https://api.openai.com/v1"),
        ],
    )
    .await
    .expect("請求");
    let reqs = server.requests().await;
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].method, "POST");
    assert_eq!(reqs[0].path, "/token");
    let form: std::collections::HashMap<String, String> = reqs[0].form.iter().cloned().collect();
    assert_eq!(form.get("grant_type"), Some(&"authorization_code".to_string()));
    assert_eq!(form.get("code"), Some(&"abc".to_string()));
    assert_eq!(form.get("code_verifier"), Some(&"ver".to_string()));
    assert_eq!(form.get("redirect_uri"), Some(&"http://127.0.0.1:1455/auth/callback".to_string()));
    assert_eq!(form.get("client_id"), Some(&"cid".to_string()));
    assert_eq!(form.get("resource"), Some(&"https://api.openai.com/v1".to_string()));
}
