//! SA-365 Chat Completions 整合測試：以本機 stub 驗證 `list_models`（設計單測試 10、11、12 的模型清單部分）。
//!
//! stub 記錄每個請求的路徑、標頭與內容，依腳本回覆。

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use serde_json::{Value, json};
use oh_my_moda_model::anthropic::KeyResolver;
use oh_my_moda_model::chat_completions::{list_models, ChatConfig, ExtraHeaders};
use oh_my_moda_model::chat_completions::config::MaxTokensField;

const VERSION: &str = "9.8.7-test";
const SENTINEL: &str = "sentinel-7f3a";

#[derive(Clone)]
struct Act(u16, Vec<(String, String)>, String);

#[derive(Clone)]
struct Recorded {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

struct Stub {
    addr: SocketAddr,
    records: Arc<Mutex<Vec<Recorded>>>,
}

impl Stub {
    fn records(&self) -> Vec<Recorded> {
        self.records.lock().unwrap().clone()
    }

    fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

fn config(base_url: &str) -> ChatConfig {
    let mut headers = ExtraHeaders::new();
    headers.insert("X-Team", SENTINEL).unwrap();
    ChatConfig {
        provider_id: "acme".into(),
        base_url: base_url.to_string(),
        model: "m1".into(),
        version: VERSION.to_string(),
        headers,
        max_tokens_field: MaxTokensField::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: Vec::new(),
        key_source: Some("env".into()),
    }
}

fn header_of(records: &[Recorded], name: &str) -> Option<String> {
    records
        .iter()
        .flat_map(|r| r.headers.iter())
        .find(|(n, _)| n == name)
        .map(|(_, v)| v.clone())
}

async fn read_request(sock: &mut TcpStream) -> Option<Recorded> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        match sock.read(&mut tmp).await {
            Ok(0) => return None,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => return None,
        }
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..pos]);
            let mut lines = head.lines();
            let request_line = lines.next()?;
            let mut parts = request_line.split_whitespace();
            let method = parts.next()?.to_string();
            let path = parts.next()?.to_string();
            let mut headers = Vec::new();
            let mut content_length = 0usize;
            for line in lines {
                if let Some((name, value)) = line.split_once(':') {
                    let name = name.trim().to_ascii_lowercase();
                    let value = value.trim().to_string();
                    if name == "content-length" {
                        content_length = value.parse().unwrap_or(0);
                    }
                    headers.push((name, value));
                }
            }
            let mut body = Vec::new();
            while body.len() < content_length {
                let need = content_length - body.len();
                let take = need.min(tmp.len());
                let n = sock.read(&mut tmp[..take]).await.ok()?;
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&tmp[..n]);
            }
            return Some(Recorded {
                method,
                path,
                headers,
                body: String::from_utf8_lossy(&body).to_string(),
            });
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
    }
}

async fn respond_status(sock: &mut TcpStream, status: u16, body: &str) {
    let head = format!(
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
        body.len()
    );
    let _ = sock.write_all(head.as_bytes()).await;
    let _ = sock.write_all(body.as_bytes()).await;
    let _ = sock.flush().await;
}

async fn stub(script: VecDeque<Act>) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let records: Arc<Mutex<Vec<Recorded>>> = Arc::new(Mutex::new(Vec::new()));
    let script: Arc<Mutex<VecDeque<Act>>> = Arc::new(Mutex::new(script));
    let server_records = records.clone();
    let server_script = script.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let records = server_records.clone();
            let script = server_script.clone();
            tokio::spawn(async move {
                let _ = read_request(&mut sock).await.map(|recorded| {
                    records.lock().unwrap().push(recorded);
                });
                let act = script.lock().unwrap().pop_front();
                match act {
                    Some(Act(code, headers, body)) => {
                        let mut head = format!("HTTP/1.1 {code} X\r\nconnection: close\r\n");
                        for (k, v) in &headers {
                            head.push_str(&format!("{k}: {v}\r\n"));
                        }
                        head.push_str(&format!("content-length: {}\r\n\r\n", body.len()));
                        let _ = sock.write_all(head.as_bytes()).await;
                        let _ = sock.write_all(body.as_bytes()).await;
                        let _ = sock.flush().await;
                    }
                    None => {
                        let _ = respond_status(&mut sock, 200, "{}").await;
                    }
                }
                let _ = sock.shutdown().await;
            });
        }
    });
    Stub { addr, records }
}

fn list_data() -> Value {
    json!({"data": [{"id": "m1"}]})
}

#[tokio::test]
async fn list_models_sends_bearer_and_custom_headers() {
    let stub = stub(VecDeque::from([Act(
        200,
        Vec::new(),
        list_data().to_string(),
    )]))
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Ok(Some("fake-key".to_string())));
    let value = list_models(&reqwest::Client::new(), &config(&base_url), Some(&resolver))
        .await
        .expect("list_models 應成功");
    let m1 = value
        .get("data")
        .and_then(|d| d.as_array())
        .and_then(|a| a.first())
        .and_then(|m| m.get("id").and_then(|i| i.as_str()))
        .unwrap();
    assert_eq!(m1, "m1");

    let records = stub.records();
    assert_eq!(records.len(), 1);
    let r = &records[0];
    assert_eq!(r.method, "GET");
    assert_eq!(r.path, "/v1/models");
    assert_eq!(header_of(&records, "user-agent").as_deref(), Some("ommd/9.8.7-test"));
    assert_eq!(header_of(&records, "x-team").as_deref(), Some(SENTINEL));
    assert_eq!(
        header_of(&records, "authorization").as_deref(),
        Some("Bearer fake-key")
    );
}

#[tokio::test]
async fn list_models_resolver_none_omits_authorization() {
    let stub = stub(VecDeque::from([Act(
        200,
        Vec::new(),
        json!({"data": []}).to_string(),
    )]))
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let result = list_models(&reqwest::Client::new(), &config(&base_url), None).await;
    result.expect("list_models 應成功");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].path, "/v1/models");
    assert!(header_of(&records, "authorization").is_none());
    assert_eq!(
        header_of(&records, "user-agent").as_deref(),
        Some("ommd/9.8.7-test")
    );
}

#[tokio::test]
async fn list_models_resolver_ok_none_omits_authorization() {
    let stub = stub(VecDeque::from([Act(
        200,
        Vec::new(),
        json!({"data": []}).to_string(),
    )]))
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Ok(None));
    let result = list_models(&reqwest::Client::new(), &config(&base_url), Some(&resolver)).await;
    result.expect("list_models 應成功");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert!(header_of(&records, "authorization").is_none());
}

#[tokio::test]
async fn list_models_resolver_err_sends_no_request() {
    let stub = stub(VecDeque::from([Act(
        200,
        Vec::new(),
        list_data().to_string(),
    )]))
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Err(anyhow::anyhow!("resolver boom")));
    let err = list_models(&reqwest::Client::new(), &config(&base_url), Some(&resolver))
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("resolver boom"), "訊息：{msg}");
    assert_eq!(stub.records().len(), 0, "解析器失敗時不得送請求");
}

#[tokio::test]
async fn list_models_401_reports_provider_host_status_key_source() {
    let stub = stub(VecDeque::from([Act(
        401,
        Vec::new(),
        json!({"error": {"message": "bad key"}}).to_string(),
    )]))
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Ok(Some("fake-key".to_string())));
    let err = list_models(&reqwest::Client::new(), &config(&base_url), Some(&resolver))
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("acme"), "須含供應商 id：{msg}");
    assert!(msg.contains("127.0.0.1"), "須含主機：{msg}");
    assert!(msg.contains("401"), "須含狀態碼：{msg}");
    assert!(msg.contains("key source: env"), "須列金鑰來源：{msg}");
    assert!(!msg.contains("fake-key"), "不得洩漏金鑰：{msg}");
    assert!(!msg.contains(SENTINEL), "不得洩漏標頭值：{msg}");
    assert_eq!(
        oh_my_moda_model::error::http_status_of(&err),
        Some(401),
        "錯誤應保留 HttpStatusError 型別"
    );
}
