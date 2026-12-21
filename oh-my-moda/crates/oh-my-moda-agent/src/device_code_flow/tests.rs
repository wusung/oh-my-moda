//! `DeviceCodeFlowHandler` 單元測試：以本機 mock IdP 驗證真實設備碼流程（REQ-252）。
use super::*;
use oh_my_moda_config::credentials::store_key;
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// 權杖端點第 1 次回 `authorization_pending`，第 2 次發權杖。
    PendingThenToken,
    /// 權杖端點一直回 `expired`。
    AlwaysExpired,
}

struct MockIdp {
    phase: Mutex<Phase>,
    token_calls: Mutex<u32>,
}

async fn read_headers(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    loop {
        match stream.read(&mut tmp).await {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

async fn serve(listener: TcpListener, idp: Arc<MockIdp>, port: u16) {
    while let Ok((mut stream, _)) = listener.accept().await {
        let idp = idp.clone();
        tokio::spawn(async move {
            let req = read_headers(&mut stream).await;
            let path = req
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("/");
            let (status, body) = if path == "/device/code" {
                (
                    "200 OK",
                    json!({
                        "device_code": "dc-1",
                        "user_code": "ABCD-EFGH",
                        "verification_uri": format!("http://127.0.0.1:{port}/device"),
                        "verification_uri_complete": format!("http://127.0.0.1:{port}/device?user_code=ABCD-EFGH"),
                        "expires_in": 300,
                        "interval": 1
                    }),
                )
            } else if path == "/device/token" {
                let mut calls = idp.token_calls.lock().unwrap();
                *calls += 1;
                let n = *calls;
                drop(calls);
                match idp.phase.lock().unwrap().clone() {
                    Phase::PendingThenToken if n == 1 => (
                        "400 Bad Request",
                        json!({"error": "authorization_pending", "error_description": "pending"}),
                    ),
                    Phase::PendingThenToken => (
                        "200 OK",
                        json!({"access_token": "mock-access-token", "expires_in": 3600}),
                    ),
                    Phase::AlwaysExpired => (
                        "400 Bad Request",
                        json!({"error": "expired", "error_description": "device_code expired"}),
                    ),
                }
            } else {
                ("404 Not Found", json!({}))
            };
            let body = serde_json::to_string(&body).unwrap();
            let resp = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}

async fn start_mock(phase: Phase) -> (u16, Arc<MockIdp>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let idp = Arc::new(MockIdp {
        phase: Mutex::new(phase),
        token_calls: Mutex::new(0),
    });
    let idp2 = idp.clone();
    tokio::spawn(async move { serve(listener, idp2, port).await });
    (port, idp)
}

#[tokio::test]
async fn device_code_flow_end_to_end() {
    let tmp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("HOME", tmp.path()) };
    let (port, _idp) = start_mock(Phase::PendingThenToken).await;
    let mut settings = Settings::default();
    settings.inference_idp_oidc = Some(format!("http://127.0.0.1:{port}"));
    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
    assert!(handler.run().await.is_ok(), "設備碼流程應完成");
    let (value, method) = store_key("moda").expect("憑證庫應寫入裝置碼憑證");
    assert_eq!(value, "mock-access-token");
    assert_eq!(method, "Device");
}

#[tokio::test]
async fn device_code_flow_expired() {
    let tmp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("HOME", tmp.path()) };
    let (port, _idp) = start_mock(Phase::AlwaysExpired).await;
    let mut settings = Settings::default();
    settings.inference_idp_oidc = Some(format!("http://127.0.0.1:{port}"));
    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
    let err = handler.run().await.err().expect("裝置碼過期應失敗");
    assert!(
        err.to_string().contains("過期"),
        "未預期的錯誤：{err}"
    );
}

#[tokio::test]
async fn device_code_flow_without_idp_uses_simulation() {
    let settings = Settings::default();
    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
    assert!(handler.run().await.is_ok(), "未設 IdP 時應保留模擬行為");
}
