//! SA-365 Chat Completions 整合測試：以本機 stub 驗證 `ChatCompletionsModel` 與 `list_models`。
//!
//! stub 記錄每個請求的路徑、標頭與內容，依腳本回覆。會改變環境變數或只能設定一次的
//! 全域狀態（custom_headers）的測試用 `isolated!()`。凡有重試可能的測試皆用 `NoWait`，
//! 不會真的等待。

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
use oh_my_moda_model::chat_completions::protocol::Protocol;
use oh_my_moda_model::custom_headers;
use oh_my_moda_model::error::http_status_of;
use oh_my_moda_model::moda::ModaModel;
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
    /// 原樣寫出 `body`（不自動加 `data:` 前綴），標頭不含 `content-length`；
    /// `keep_open` 為真時寫完後保持連線不關閉。
    SseRaw { body: String, keep_open: bool },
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

    /// base URL 含 `/v1`（依 REQ-323，ommd 不自動補 `/v1`；模型清單與對話都用此網址）。
    fn url(&self) -> String {
        format!("http://{}/v1", self.addr)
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
        protocol: Protocol::default(),
        reasoning_summary: false,
    }
}

fn config_with_limit(base_url: &str, limit: u32) -> ChatConfig {
    let mut c = config(base_url);
    c.limit_output = Some(limit);
    c
}

fn config_max_completion_tokens(base_url: &str) -> ChatConfig {
    let mut c = config(base_url);
    c.max_tokens_field = MaxTokensField::MaxCompletionTokens;
    c
}

fn model(base_url: &str, resolver: KeyResolver) -> ChatCompletionsModel {
    ChatCompletionsModel::new(config(base_url), Some(resolver))
        .with_retry_timer(Arc::new(NoWait))
}

fn model_with_retry(base_url: &str, resolver: KeyResolver) -> ChatCompletionsModel {
    ChatCompletionsModel::new(config(base_url), Some(resolver))
        .with_retry_policy(RetryPolicy { max_retries: 1, base_delay: Duration::ZERO, ..Default::default() })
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
            // 本文可能和標頭在同一次讀取中到達，不可丟棄已讀到的內容。
            let mut body = buf[pos + 4..].to_vec();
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

/// 傳回 `true` 表示呼叫端應保持連線不 shutdown（伺服器保持連線）。
async fn respond(sock: &mut TcpStream, act: &Act) -> bool {
    let keep_alive = match act {
        Act::Http(code, headers, body) => {
            let mut head = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n",
                body.len()
            );
            for (k, v) in headers {
                head.push_str(&format!("{k}: {v}\r\n"));
            }
            head.push_str("\r\n");
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
            false
        }
        Act::Sse(events) => {
            let body: String = events.iter().map(|e| format!("data: {e}\n\n")).collect();
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                body.len()
            );
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
            false
        }
        Act::SseThenDrop(events) => {
            let body: String = events.iter().map(|e| format!("data: {e}\n\n")).collect();
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                body.len() + 100
            );
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
            false
        }
        Act::SseRaw { body, keep_open } => {
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n"
            );
            let _ = sock.write_all(head.as_bytes()).await;
            let _ = sock.write_all(body.as_bytes()).await;
            if *keep_open {
                // 保持連線不關閉，模擬伺服器回覆後不斷線的情況。
                std::future::pending::<()>().await;
            }
            false
        }
    };
    let _ = sock.flush().await;
    keep_alive
}

async fn start_stub(script: Vec<Act>) -> Stub {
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
                    Some(act) => {
                        let keep_alive = respond(&mut sock, &act).await;
                        if !keep_alive {
                            let _ = sock.shutdown().await;
                        }
                    }
                    None => {
                        let _ = respond(&mut sock, &Act::Http(200, Vec::new(), "{}".to_string())).await;
                        let _ = sock.shutdown().await;
                    }
                }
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

/// `delta: {}`、`finish_reason: "length"`、沒內容的片段（設計單測試 7）。
fn sse_length() -> Vec<Value> {
    vec![serde_json::from_str(r#"{"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {}, "finish_reason": "length"}]}"#).unwrap()]
}

#[tokio::test]
async fn list_models_sends_bearer_and_custom_headers() {
    let stub = start_stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"data": [{"id": "m1"}]}).to_string(),
    )])
    .await;
    let base_url = &stub.url();
    let resolver: KeyResolver = Arc::new(|| Ok(Some(FAKE_KEY.to_string())));
    let value = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(base_url),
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
        header_of(&records, "authorization"),
        Some(format!("Bearer {FAKE_KEY}"))
    );
}

#[tokio::test]
async fn list_models_resolver_none_omits_authorization() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), json!({"data": []}).to_string())]).await;
    let base_url = &stub.url();
    let result = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(base_url),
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
    let stub = start_stub(vec![Act::Http(200, Vec::new(), json!({"data": []}).to_string())]).await;
    let base_url = &stub.url();
    let resolver: KeyResolver = Arc::new(|| Err::<Option<String>, _>(anyhow::anyhow!("resolver boom")));
    let err = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(base_url),
        Some(&resolver),
    )
    .await
    .unwrap_err();
    assert!(err.to_string().contains("resolver boom"));
    assert_eq!(stub.records().len(), 0, "解析器失敗時不得送請求");
}

#[tokio::test]
async fn list_models_401_reports_provider_host_status_key_source() {
    let stub = start_stub(vec![Act::Http(
        401,
        Vec::new(),
        json!({"error": {"message": "bad key"}}).to_string(),
    )])
    .await;
    let base_url = &stub.url();
    let resolver: KeyResolver = Arc::new(|| Ok(Some(FAKE_KEY.to_string())));
    let err = oh_my_moda_model::chat_completions::list_models(
        &reqwest::Client::new(),
        &config(base_url),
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
    // 有 finish_reason：成功且只送 1 個請求；標頭正確
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 1, "有 finish_reason 應只送 1 個請求");
    let records = stub.records();
    let r = &records[0];
    assert_eq!(r.path, "/v1/chat/completions");
    assert_eq!(r.method, "POST");
    assert_eq!(
        header_of(&records, "authorization"),
        Some(format!("Bearer {FAKE_KEY}"))
    );
    assert_eq!(header_of(&records, "x-team").as_deref(), Some(SENTINEL));
    assert_eq!(
        header_of(&records, "user-agent").as_deref(),
        Some("ommd/9.8.7-test")
    );
}

#[tokio::test]
async fn sse_no_finish_reason_is_error() {
    // 沒 finish_reason 就中斷 → 錯誤（max_retries: 0，不重試；訊息含 acme，不含 finish_reason）
    let stub = start_stub(vec![Act::SseThenDrop(sse_events_no_finish())]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))))
        .with_retry_policy(RetryPolicy { max_retries: 0, base_delay: Duration::ZERO, ..Default::default() });
    let err = m.generate("hi", None).await.unwrap_err();
    assert_eq!(stub.records().len(), 1, "中斷前不應重試：{}", stub.records().len());
    assert!(err.to_string().contains("acme"), "訊息應含 acme：{err}");
}

#[tokio::test]
async fn sse_finish_reason_then_interruption_succeeds() {
    // 有 finish_reason 後才中斷 → 回應已完整，成功，文字 hello，1 個請求
    let stub = start_stub(vec![Act::SseThenDrop(sse_events("stop"))]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))))
        .with_retry_policy(RetryPolicy { max_retries: 0, base_delay: Duration::ZERO, ..Default::default() });
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 1, "應只送 1 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn sse_done_only_is_error() {
    // 只有 [DONE]、沒內容 → 錯誤（可重試的中斷，max_retries: 0 斷言 1 個請求）
    let stub = start_stub(vec![Act::SseRaw {
        body: "data: [DONE]\n\n".to_string(),
        keep_open: false,
    }])
    .await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))))
        .with_retry_policy(RetryPolicy { max_retries: 0, base_delay: Duration::ZERO, ..Default::default() });
    let err = m.generate("hi", None).await.unwrap_err();
    assert_eq!(stub.records().len(), 1, "不應重試：{}", stub.records().len());
    assert!(err.to_string().contains("acme"), "訊息應含 acme：{err}");
}

#[tokio::test]
async fn sse_done_keep_alive_succeeds_within_5s() {
    // 收到 [DONE] 後伺服器保持連線：客戶端不應等到閒置逾時，5 秒內成功
    // 第一段：有 finish_reason 後再送 [DONE]，客戶端應成功；伺服器保持連線。
    let first_body = format!(
        "data: {}\n\ndata: [DONE]\n\n",
        sse_events("stop")[0]
    );
    // 對照：與第一段相同，只少 [DONE]，伺服器保持連線 → 應逾時（證明回覆是因為 [DONE] 才結束）。
    let no_done_body = format!("data: {}\n\n", sse_events("stop")[0]);
    let stub = start_stub(vec![
        Act::SseRaw { body: first_body.clone(), keep_open: true },
        Act::SseRaw { body: no_done_body.clone(), keep_open: true },
    ])
    .await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = tokio::time::timeout(Duration::from_secs(5), m.generate("hi", None))
        .await
        .expect("5 秒內應回覆")
        .expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 1);

    // 對照：同樣保持連線但沒有 [DONE]，應逾時。
    let err = tokio::time::timeout(Duration::from_secs(1), m.generate("hi", None)).await;
    assert!(err.is_err(), "沒有 [DONE] 時應逾時而非成功");
}

#[tokio::test]
async fn status_503_then_success_two_requests() {
    // 503 後成功：共 2 個請求（NoWait，不真實等待）
    let stub = start_stub(vec![
        Act::Http(503, Vec::new(), json!({"error": {"message": "overloaded", "type": "server_error"}}).to_string()),
        Act::Sse(sse_events("stop")),
    ])
    .await;
    let m = model_with_retry(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    assert_eq!(stub.records().len(), 2, "503 後應重試 1 次，共 2 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn status_401_one_request_no_key_leak() {
    // 401：只有 1 個請求，訊息含供應商 id 與 key_source，不含金鑰
    let stub = start_stub(vec![Act::Http(
        401,
        Vec::new(),
        json!({"error": {"message": "bad key", "code": 401}}).to_string(),
    )])
    .await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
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
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(None)));
    let out = m.generate("hi", None).await.expect("應成功");
    assert_eq!(out.text, "hello");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert!(header_of(&records, "authorization").is_none());
}

#[tokio::test]
async fn resolver_err_sends_no_request() {
    // 解析器 Err：0 個請求
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(&stub.url(), Arc::new(|| Err::<Option<String>, _>(anyhow::anyhow!("resolver boom"))));
    let err = m.generate("hi", None).await.unwrap_err();
    assert!(err.to_string().contains("resolver boom"));
    assert_eq!(stub.records().len(), 0, "解析器失敗時不得送請求");
}

#[tokio::test]
async fn status_length_no_limit_error() {
    // 設計單測試 7：回覆 finish_reason: "length" 且沒內容
    // 沒有上限 → 錯誤含 provider's output token limit、不含 0 output token 與 no key configured，1 個請求
    let stub = start_stub(vec![Act::Sse(sse_length())]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("provider's output token limit"), "訊息：{msg}");
    assert!(!msg.contains("0 output token maximum"), "不應含 0 output token：{msg}");
    assert!(!msg.contains("no key configured"), "不應含 no key configured：{msg}");
    assert_eq!(stub.records().len(), 1, "1 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn status_length_with_limit_error() {
    // limit_output: 50 → 錯誤含 50 output token maximum、不含 provider's output token limit，1 個請求
    let stub = start_stub(vec![Act::Sse(sse_length())]).await;
    let m = ChatCompletionsModel::new(config_with_limit(&stub.url(), 50), Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let err = m.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("50 output token maximum"), "訊息：{msg}");
    assert!(!msg.contains("provider's output token limit"), "不應含 provider's output token limit：{msg}");
    assert_eq!(stub.records().len(), 1, "1 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn json_body_normal_and_error() {
    // content-type: application/json 的正常回覆（message 格式）取得文字
    let stub = start_stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "message": {"role": "assistant", "content": "hi"}, "finish_reason": "stop"}]}).to_string(),
    )])
    .await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let out = m.generate("hi", None).await.expect("JSON 正常回覆應成功");
    assert_eq!(out.text, "hi");

    // {"error": …} 回錯且含供應商說明與 boom
    let stub2 = start_stub(vec![Act::Http(
        200,
        Vec::new(),
        json!({"error": {"message": "boom", "type": "invalid_request_error"}}).to_string(),
    )])
    .await;
    let m2 = model(&stub2.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m2.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("acme"), "須含供應商說明：{msg}");
    assert!(msg.contains("boom"), "訊息應含 boom：{msg}");
    assert!(!msg.contains(FAKE_KEY), "不得洩漏金鑰：{msg}");
}

#[tokio::test]
async fn sse_mid_stream_error() {
    // 串流中途 {"error": {"message": "boom", …}} → 錯誤含 boom 與 acme
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "he"}}]}),
        json!({"error": {"message": "boom", "type": "server_error", "code": 500}}),
    ])])
    .await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m.generate("hi", None).await.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("boom"), "訊息應含 boom：{msg}");
    assert!(msg.contains("acme"), "訊息應含 acme：{msg}");
    assert_eq!(stub.records().len(), 1, "1 個請求：{}", stub.records().len());
}

#[tokio::test]
async fn status_302_not_followed() {
    // 302 到另一個 stub（不同埠）：該 stub 收到 0 個請求，第一個請求回錯
    let stub2 = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let stub1 = start_stub(vec![Act::Http(
        302,
        vec![("location".to_string(), stub2.url())],
        "".to_string(),
    )])
    .await;
    let m = model(&stub1.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let err = m.generate("hi", None).await.unwrap_err();
    let _ = err;
    assert_eq!(stub1.records().len(), 1, "應打 stub1 1 次：{}", stub1.records().len());
    assert_eq!(stub2.records().len(), 0, "302 不應被跟隨，stub2 應收到 0 個請求");

    // 對照：同一設定直接打 stub2 會收到 1 個請求
    let m2 = model(&stub2.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let _ = m2.generate("hi", None).await.expect("對照應成功");
    assert_eq!(stub2.records().len(), 1, "直接打 stub2 應收到 1 個請求");
}

#[tokio::test]
async fn ommd_max_tokens_affects_request() {
    crate::isolated::isolated!();
    unsafe { std::env::set_var("OMMD_MAX_TOKENS", "80") };
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = ChatCompletionsModel::new(config(&stub.url()), Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate("hi", None).await.expect("應成功");
    unsafe { std::env::remove_var("OMMD_MAX_TOKENS") };
    assert_eq!(stub.records().len(), 1);
    assert!(
        stub.records()[0].body.contains("\"max_tokens\":80"),
        "OMMD_MAX_TOKENS 應影響請求：{}",
        stub.records()[0].body
    );
}

#[tokio::test]
async fn ommd_max_tokens_absent_when_no_limit() {
    // 沒有任何上限時，本文沒有 max_tokens 也沒有 max_completion_tokens
    crate::isolated::isolated!();
    unsafe { std::env::remove_var("OMMD_MAX_TOKENS") };
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = ChatCompletionsModel::new(config(&stub.url()), Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate("hi", None).await.expect("應成功");
    assert_eq!(stub.records().len(), 1);
    let body = &stub.records()[0].body;
    assert!(!body.contains("max_tokens"), "本文不應含 max_tokens：{body}");
    assert!(!body.contains("max_completion_tokens"), "本文不應含 max_completion_tokens：{body}");
}

#[tokio::test]
async fn max_completion_tokens_field_used() {
    // max_tokens_field 選 max_completion_tokens 時，只有 max_completion_tokens
    crate::isolated::isolated!();
    unsafe { std::env::remove_var("OMMD_MAX_TOKENS") };
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    // 帶 limit_output 才會送上限欄位
    let mut c = config_max_completion_tokens(&stub.url());
    c.limit_output = Some(77);
    let m = ChatCompletionsModel::new(c, Some(Arc::new(|| Ok(Some(FAKE_KEY.to_string())))))
        .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate("hi", None).await.expect("應成功");
    assert_eq!(stub.records().len(), 1);
    let body = &stub.records()[0].body;
    assert!(body.contains("\"max_completion_tokens\":77"), "應送 max_completion_tokens：{body}");
    assert!(!body.contains("max_tokens"), "不應送 max_tokens：{body}");
}

#[tokio::test]
async fn custom_headers_not_sent_by_chat_completions() {
    crate::isolated::isolated!();
    custom_headers::install("OMMD_TEST_CH", "x-custom-header: custom-value");
    let stub = start_stub(vec![Act::Sse(sse_events("stop"))]).await;
    let m = model(&stub.url(), Arc::new(|| Ok(Some(FAKE_KEY.to_string()))));
    let _ = m.generate("hi", None).await.expect("應成功");
    let records = stub.records();
    assert_eq!(records.len(), 1);
    assert_eq!(header_of(&records, "x-custom-header"), None, "ChatCompletionsModel 不應送 custom_headers 標頭");
    assert_eq!(header_of(&records, "x-team").as_deref(), Some(SENTINEL));
    assert_eq!(
        header_of(&records, "user-agent").as_deref(),
        Some("ommd/9.8.7-test")
    );

    // ModaModel 對照：同一行程內會送 custom_headers 標頭（網址不帶 /v1）。
    // 它先以 GET 查模型清單（第 1 個回應），再送 POST（第 2 個回應）；只看 POST。
    let reply = json!({"choices": [{"message": {"content": "ok"}}]});
    let stub2 = start_stub(vec![
        Act::Http(404, Vec::new(), "{}".to_string()),
        Act::Http(200, Vec::new(), reply.to_string()),
    ])
    .await;
    let moda = ModaModel::new(format!("http://{}", stub2.addr), Some(FAKE_KEY.to_string()))
        .with_default_model(Some("m".into()));
    let generation = moda.generate("hi", None).await.expect("Moda 應成功");
    assert_eq!(generation.text, "ok");
    let posts: Vec<_> = stub2.records().into_iter().filter(|r| r.method == "POST").collect();
    assert_eq!(posts.len(), 1);
    assert_eq!(header_of(&posts, "x-custom-header").as_deref(), Some("custom-value"));
}
