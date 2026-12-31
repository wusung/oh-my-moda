//! `DeviceCodeFlowHandler` 單元測試：以本機 mock IdP 驗證真實設備碼流程（REQ-252）。
use super::*;
use crate::agent::tests::{HOME_LOCK, isolated_home, set_home};
use oh_my_moda_config::credentials::{store_key_from_json, store_path};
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
    token_bodies: Mutex<Vec<serde_json::Value>>,
    body_error: Mutex<Option<String>>,
}

/// 讀取 HTTP 請求標頭與 body（依 Content-Length 讀取本體）。
async fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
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
    let sep = buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(buf.len());
    let headers = String::from_utf8_lossy(&buf[..sep]).to_string();
    let mut body = buf[sep.saturating_add(4)..].to_vec();
    let content_length: usize = headers
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            (k.trim_end().to_ascii_lowercase() == "content-length").then_some(v.trim())
        })
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    while body.len() < content_length {
        let mut chunk = vec![0u8; (content_length - body.len()).min(4096)];
        match stream.read(&mut chunk).await {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&chunk[..n]),
            Err(_) => break,
        }
    }
    (headers, body)
}

async fn serve(listener: TcpListener, idp: Arc<MockIdp>, port: u16) {
    while let Ok((mut stream, _)) = listener.accept().await {
        let idp = idp.clone();
        tokio::spawn(async move {
            let (req, body_bytes) = read_request(&mut stream).await;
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
                if let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&body_bytes) {
                    idp.token_bodies.lock().unwrap().push(parsed);
                } else {
                    idp.body_error
                        .lock()
                        .unwrap()
                        .replace(format!("token 請求 body 解析失敗：{body_bytes:?}"));
                }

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
        token_bodies: Mutex::new(Vec::new()),
        body_error: Mutex::new(None),
    });
    let idp2 = idp.clone();
    tokio::spawn(async move { serve(listener, idp2, port).await });
    (port, idp)
}

#[tokio::test]
async fn device_code_flow_end_to_end() {
    // HOME 會被改為測試專用的臨時目錄，須與其他改 HOME 的測試共用鎖，
    // 避免並行測試互擾（見 D-190；store_path()/dirs::home_dir() 讀取程序級 HOME）。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
    let (port, idp) = start_mock(Phase::PendingThenToken).await;
    let mut settings = Settings::default();
    settings.inference_idp_oidc = Some(format!("http://127.0.0.1:{port}"));
    let handler = DeviceCodeFlowHandler::with_client(Arc::new(settings), reqwest::Client::new());
    assert!(handler.run().await.is_ok(), "設備碼流程應完成");
    let store = std::fs::read_to_string(store_path().unwrap()).unwrap();
    let (value, method) = store_key_from_json(&store, "moda").expect("憑證庫應寫入裝置碼憑證");
    assert_eq!(value, "mock-access-token");
    assert_eq!(method, "Device");

    // 權杖端點請求 body 必須符合 IdP 端點契約：device_code + grant_type，不得出現 deviceCode
    let bodies = idp.token_bodies.lock().unwrap();
    assert!(!bodies.is_empty(), "權杖端點應收到請求");
    for b in bodies.iter() {
        assert_eq!(
            b.get("device_code").and_then(|v| v.as_str()),
            Some("dc-1"),
            "請求 body 應攜帶 device_code：{b}"
        );
        assert_eq!(
            b.get("grant_type").and_then(|v| v.as_str()),
            Some("urn:ietf:params:oauth:grant-type:device_code"),
            "請求 body 應攜帶 RFC 8628 grant_type：{b}"
        );
        assert!(b.get("deviceCode").is_none(), "不得發送非契約欄位 deviceCode：{b}");
    }
    assert!(idp.body_error.lock().unwrap().is_none(), "所有請求 body 應可解析為 JSON");
}

#[tokio::test]
async fn device_code_flow_expired() {
    // 同上：改 HOME 時與其他測試共用 HOME_LOCK。
    let _guard = HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = isolated_home();
    set_home(home.path());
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
