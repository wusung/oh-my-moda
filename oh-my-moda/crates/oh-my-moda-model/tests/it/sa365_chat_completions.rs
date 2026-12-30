//! SA-365 Chat Completions 整合測試：以本機 stub 驗證 `ChatCompletionsModel` 與 `list_models`。
//!
//! stub 記錄每個請求的路徑、標頭與內容，依腳本回覆。會改變環境變數的測試用
//! `isolated!()`。

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use serde_json::{Value, json};
use oh_my_moda_model::anthropic::KeyResolver;
use oh_my_moda_model::chat_completions::{ChatCompletionsModel, ChatConfig, ExtraHeaders};
use oh_my_moda_model::chat_completions::config::MaxTokensField;
use oh_my_moda_model::error::http_status_of;
use oh_my_moda_model::retry::{RetryPolicy, RetryTimer};
use oh_my_moda_model::traits::Model;

const VERSION: &str = "9.8.7-test";
const SENTINEL: &str = "sentinel-7f3a";
const FAKE_KEY: &str = "fake-key-7f3a9c";

/// 不真的等待：讓 503 重試立即重送，測試不耗時。
#[derive(Debug, Default)]
struct NoWait;

#[async_trait::async_trait]
impl RetryTimer for NoWait {
    fn jitter(&self) -> f64 {
        0.0
    }
    async fn sleep(&self, _delay: Duration) {}
}

#[derive(Clone)]
enum Act {
    Http(u16, Vec<(String, String)>, String),
    /// SSE 本體（`text/event-stream`），每事件一行 `data: {...}\n\n`。
    Sse(Vec<Value>),
    /// SSE 本體，但 `content-length` 誤寫大於實體，寫完立即關閉連線（模擬中斷）。
    SseThenDrop(Vec<Value>),
}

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

fn config_with_limit(base_url: &str, limit: u32) -> ChatConfig {
    let mut c = config(base_url);
    c.limit_output = Some(limit);
    c
}

fn model(base_url: &str, resolver: KeyResolver) -> ChatCompletionsModel {
    ChatCompletionsModel::new(config(base_url), Some(resolver))
}

fn model_with_retry(base_url: &str, resolver: KeyResolver) -> ChatCompletionsModel {
    ChatCompletionsModel::new(config(base_url), Some(resolver))
        .with_retry_policy(RetryPolicy { max_retries: 1, base_delay: Duration::ZERO })
        .with_retry_timer(Arc::new(NoWait))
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

async fn respond(sock: &mut TcpStream, act: &Act) {
    match act {
        Act::Http(code, headers, body) => {
            let head = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                body.len()
            );
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
        }
        Act::Sse(events) | Act::SseThenDrop(events) => {
            let body: String = events.iter().map(|e| format!("data: {e}\n\n")).collect();
            let head = match act {
                Act::SseThenDrop(_) => format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                    body.len() + 100
                ),
                _ => format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                    body.len()
                ),
            };
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
        }
    }
    let _ = sock.flush().await;
}

async fn stub(script: Vec<Act>) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let records: Arc<Mutex<Vec<Recorded>>> = Arc::new(Mutex::new(Vec::new()));
    let server_records = records.clone();
    let script: Arc<Mutex<VecDeque<Act>>> = Arc::new(Mutex::new(script.into_iter().collect::<VecDeque<_>>()));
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
                    Some(act) => respond(&mut sock, &act).await,
                    None => {
                        let _ = respond(&mut sock, &Act::Http(200, Vec::new(), "{}".to_string())).await;
                    }
                }
                let _ = sock.shutdown().await;
            });
        }
    });
    Stub { addr, records }
}

fn sse_events(finish: &str) -> Vec<Value> {
    vec![json!({
        "id": "cmpl-1",
        "model": "m1",
        "choices": [{"index": 0, "delta": {"content": "hello"}, "finish_reason": finish}],
    })]
}

fn sse_events_no_finish() -> Vec<Value> {
    vec![json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "hello"}}]})]
}

#[tokio::test]
async fn list_models_sends_bearer_and_custom_headers() {
    let stub = stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"data": [{"id": "m1"}]}).to_string(),
    )])
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Ok(Some(FAKE_KEY.to_string())));
    let value = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(&base_url),
        Some(&resolver),
    )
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
        Some(format!("Bearer {FAKE_KEY}"))
    );
}

#[tokio::test]
async fn list_models_resolver_none_omits_authorization() {
    let stub = stub(vec![Act::Http(200, Vec::new(), json!({"data": []}).to_string())]).await;
    let base_url = format!("{}/v1/", stub.url());
    let result = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(&base_url),
        None,
    )
    .await;
    result.expect("list_models 應成功");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].path, "/v1/models");
    assert!(header_of(&records, "authorization").is_none());
}

#[tokio::test]
async fn list_models_resolver_err_sends_no_request() {
    let stub = stub(vec![Act::Http(200, Vec::new(), json!({"data": []}).to_string())]).await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Err::<Option<String>, _>(anyhow::anyhow!("resolver boom")));
    let err = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(&base_url),
        Some(&resolver),
    )
    .await
    .unwrap_err();
    assert!(err.to_string().contains("resolver boom"));
    assert_eq!(stub.records().len(), 0, "解析器失敗時不得送請求");
}

#[tokio::test]
async fn list_models_401_reports_provider_host_status_key_source() {
    let stub = stub(vec![Act::Http(
        401,
        Vec::new(),
        json!({"error": {"message": "bad key"}}).to_string(),
    )])
    .await;
    let base_url = format!("{}/v1/", stub.url());
    let resolver: KeyResolver = Arc::new(|| Ok(Some(FAKE_KEY.to_string())));
    let err = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(&base_url),
        Some(&resolver),
    )
    .await
    .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("acme"), "須含供應商 id：{msg}");
    assert!(msg.contains("127.0.0.1"), "須含主機：{msg}");
    assert!(msg.contains("401"), "須含狀態碼：{msg}");
    assert!(msg.contains("key source: env"), "須列金鑰來源：{msg}");
    assert!(!msg.contains(FAKE_KEY), "不得洩漏金鑰：{msg}");
    assert!(!msg.contains(SENTINEL), "不得洩漏標頭值：{msg}");
    assert_eq!(http_status_of(&err), Some(401), "錯誤應保留 HttpStatusError 型別");
}

// --- ChatCompletionsModel 生成測試（設計單測試 5～10、12～15、18）---

#[tokio::test]
async fn sse_with_finish_reason_succeeds_one_request() {
    // 有 finish_reason 後連線關閉：成功且只送 1 個請求
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 1, "有 finish_reason 應只送 1 個請求");
    let r = &stub.records()[0];
    assert_eq!(r.path, "/chat/completions");
    assert_eq!(r.method, "POST");
    assert_eq!(header_of(&stub.records(), "authorization").as_deref(), Some(format!("Bearer {FAKE_KEY}")));
    assert!(!r.body.contains("0 output token maximum"));
}

#[tokio::test]
async fn sse_no_finish_reason_is_error() {
    // 沒 finish_reason 就中斷 → 錯誤
    let stub = stub(vec![Act::SseThenDrop(sse_events_no_finish())]).await;
    let m = model(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m.generate("hi", None).await.unwrap_err();
    assert!(stub.records().len() == 1, "中斷前不應重試");
    let _ = err;
}

#[tokio::test]
async fn max_tokens_with_limit_sent_once() {
    // 帶上限：只送 1 個請求，payload 含 max_tokens
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = ChatCompletionsModel::new(config_with_limit(stub.url(), 50), Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 1);
    assert!(stub.records()[0].body.contains("\"max_tokens\":50"), "body：{}", stub.records()[0].body);
}

#[tokio::test]
async fn max_tokens_without_limit_no_zero_output_token_message() {
    // 沒上限且沒 length 停止：訊息不含 "0 output token"
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let _ = m.generate("hi", None).await.expect("應成功");
    assert_eq!(stub.records().len(), 1);
    assert!(!stub.records()[0].body.contains("0 output token maximum"));
}

#[tokio::test]
async fn status_503_then_success_two_requests() {
    // 503 後成功：共 2 個請求
    let stub = stub(vec![
        Act::Http(503, Vec::new(), json!({"error": {"message": "overloaded", "type": "server_error"}}).to_string()),
        Act::Sse(sse_events("stop")),
    ])
    .await;
    let m = model_with_retry(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 2, "503 後應重試 1 次，共 2 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn status_401_one_request_no_key_leak() {
    // 401：只有 1 個請求，訊息含供應商 id 與 key_source，不含金鑰
    let stub = stub(vec![Act::Http(
        401,
        Vec::new(),
        json!({"error": {"message": "bad key", "code": 401}}).to_string(),
    )])
    .await;
    let m = model(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("acme"), "須含供應商 id：{msg}");
    assert!(msg.contains("127.0.0.1"), "須含主機：{msg}");
    assert!(msg.contains("401"), "須含狀態碼：{msg}");
    assert!(msg.contains("key source: env"), "須列金鑰來源：{msg}");
    assert!(!msg.contains(FAKE_KEY), "不得洩漏金鑰：{msg}");
    assert!(!msg.contains(SENTINEL), "不得洩漏標頭值：{msg}");
    assert_eq!(stub.records().len(), 1, "401 不應重試：{}", stub.records().len());
    assert_eq!(http_status_of(&err), Some(401));
}

#[tokio::test]
async fn resolver_ok_none_omits_authorization_and_succeeds() {
    // Ok(None)：沒有 authorization 標頭且回覆正常
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(stub.url(), Arc::new(|| Ok(None)));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert!(header_of(&records, "authorization").is_none());
}

#[tokio::test]
async fn resolver_err_sends_no_request() {
    // 解析器 Err：0 個請求
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(stub.url(), Arc::new(|| Err::<Option<String>, _>(anyhow::anyhow!("resolver boom"))));
    let err = m.generate("hi", None).await.unwrap_err();
    assert!(err.to_string().contains("resolver boom"));
    assert_eq!(stub.records().len(), 0, "解析器失敗時不得送請求");
}

#[tokio::test]
async fn json_body_normal_and_error() {
    // content-type: application/json 的正常回覆取得文字
    let stub = stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "hi"}, "finish_reason": "stop"}]}).to_string(),
    )])
    .await;
    let m = model(stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("JSON 正常回覆應成功");
    assert_eq!(out.text, "hi");

    // {"error": …} 回錯且含供應商說明
    let stub2 = stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"error": {"message": "boom", "type": "invalid_request_error"}}).to_string(),
    )])
    .await;
    let m2 = model(stub2.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m2.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("acme"), "須含供應商說明：{msg}");
    assert!(!msg.contains(FAKE_KEY), "不得洩漏金鑰：{msg}");
}

#[tokio::test]
async fn status_302_not_followed() {
    // 302 到另一個 stub：該 stub 收到 0 個請求；對照直接打該 stub 會收到 1 個
    let stub2 = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let stub1 = stub(vec![Act::Http(
        302,
        vec![("location".to_string(), stub2.url())],
        "".to_string(),
    )])
    .await;
    let m = model(stub1.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let _ = m.generate("hi", None).await;
    assert_eq!(stub1.records().len(), 1, "應打 stub1 1 次");
    assert_eq!(stub2.records().len(), 0, "302 不應被跟隨，stub2 應收到 0 個請求");

    // 對照：同一設定直接打 stub2 會收到 1 個請求
    let m2 = model(stub2.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let _ = m2.generate("hi", None).await.expect("對照應成功");
    assert_eq!(stub2.records().len(), 1, "直接打 stub2 應收到 1 個請求");
}

#[tokio::test]
async fn ommd_max_tokens_affects_request() {
    crate::isolated::isolated!();
    std::env::set_var("OMMD_MAX_TOKENS", "80");
    let stub = stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = ChatCompletionsModel::new(config(stub.url()), Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate("hi", None).await.expect("應成功");
    std::env::remove_var("OMMD_MAX_TOKENS");
    assert_eq!(stub.records().len(), 1);
    assert!(
        stub.records()[0].body.contains("\"max_tokens\":80"),
        "OMMD_MAX_TOKENS 應影響請求：{}",
        stub.records()[0].body
    );
}
