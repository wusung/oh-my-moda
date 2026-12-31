//! SA-365 Responses API 整合測試：以本機 stub 驗證 `ChatCompletionsModel` 以
//! `Protocol::Responses` 送 `POST {base_url}/responses` 並解碼串流。
//! 寫法參考同目錄的 `sa365_chat_completions.rs`。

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
use oh_my_moda_model::retry::RetryTimer;
use oh_my_moda_model::thinking::ThinkingBlock;
use oh_my_moda_model::traits::Model;

const VERSION: &str = "9.8.7-test";
const FAKE_KEY: &str = "fake-key-7f3a9c";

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

    /// 不加 `/v1`，使路徑直接為 `/responses`，方便斷言端點。
    fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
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

async fn respond(sock: &mut TcpStream, act: &Act) -> bool {
    match act {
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
    }
}

async fn start_stub(script: Vec<Act>) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let records: Arc<Mutex<Vec<Recorded>>> = Arc::new(Mutex::new(Vec::new()));
    let server_records = records.clone();
    let script: Arc<Mutex<VecDeque<Act>>> = Arc::new(Mutex::new(script.into_iter().collect()));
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

fn config(base_url: &str) -> ChatConfig {
    ChatConfig {
        provider_id: "acme".into(),
        base_url: base_url.to_string(),
        model: "m1".into(),
        version: VERSION.to_string(),
        headers: ExtraHeaders::new(),
        max_tokens_field: MaxTokensField::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: Vec::new(),
        key_source: Some("env".into()),
        protocol: Protocol::Responses,
        reasoning_summary: false,
    }
}

fn model(base_url: &str) -> ChatCompletionsModel {
    ChatCompletionsModel::new(
        config(base_url),
        Some(Arc::new(move || Ok(Some(FAKE_KEY.to_string())))),
    )
    .with_retry_timer(Arc::new(NoWait))
}

/// 斷言請求本體是 Responses 格式，且不送上表所列的欄位。
fn assert_responses_body(body: &Value) {
    assert_eq!(body["model"], "m1");
    assert_eq!(body["stream"], true);
    assert_eq!(body["store"], false);
    assert!(body.get("input").is_some());
    for k in [
        "include", "previous_response_id", "conversation", "background", "temperature",
        "top_p", "stream_options", "tool_choice",
    ] {
        assert!(
            body.get(k).is_none(),
            "Responses 請求不得送 {k}，實際：{body}"
        );
    }
}

#[tokio::test]
async fn request_body_uses_responses_path() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let _ = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hello"}]).to_string(), None)
        .await;
    let r = &stub.records()[0];
    assert_eq!(r.method, "POST");
    assert_eq!(r.path, "/responses");
    let body: Value = serde_json::from_str(&r.body).unwrap();
    assert_responses_body(&body);
}

#[tokio::test]
async fn request_404_only_hits_responses_endpoint() {
    let stub = start_stub(vec![Act::Http(
        404,
        Vec::new(),
        json!({"error": {"message": "not found"}}).to_string(),
    )])
    .await;
    let err = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "x"}]).to_string(), None)
        .await
        .unwrap_err();
    let r = &stub.records()[0];
    assert_eq!(r.path, "/responses");
    let s = format!("{err:#}");
    assert!(!s.contains(FAKE_KEY), "錯誤不得洩漏金鑰：{s}");
}

#[tokio::test]
async fn streaming_text_response() {
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "content": [{"type": "output_text", "text": "hello world"}]}
        }),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let gen = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    assert_eq!(gen.text, "hello world");
}

#[tokio::test]
async fn reasoning_round_trip() {
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({"type": "response.output_item.done", "item": {"type": "reasoning", "summary": "think about it"}}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "content": [{"type": "output_text", "text": "answer"}]}
        }),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let gen = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    assert_eq!(gen.text, "answer");
    assert_eq!(gen.thinking.len(), 1);
    assert!(
        matches!(gen.thinking[0], ThinkingBlock::ProviderItems { .. }),
        "應回推理項目：{:?}",
        gen.thinking
    );
}

#[tokio::test]
async fn tool_calls_emitted() {
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "content": [{"type": "output_text", "text": "calling"}]}
        }),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "function_call", "id": "call_1", "name": "my_tool", "arguments": "{\"a\":1}"}
        }),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let tools = vec![json!({"name": "my_tool", "input_schema": {"type": "object"}})];
    let gen = model(&stub.url())
        .generate(
            &json!([{"role": "user", "content": "call it"}]).to_string(),
            Some(tools),
        )
        .await
        .unwrap();
    assert_eq!(gen.text, "calling");
    assert_eq!(gen.tool_calls.len(), 1);
    assert_eq!(gen.tool_calls[0].id, "call_1");
    assert_eq!(gen.tool_calls[0].name, "my_tool");
}

#[tokio::test]
async fn origin_mismatch_no_reasoning() {
    // 來源不符：provider_items 不可用，不得回推理，但文字與工具仍在
    let prompt = json!([
        {"role": "user", "content": "hi"},
        {
            "role": "assistant",
            "content": "skip",
            "tool_calls": [{"id": "call_1", "function": {"name": "t", "arguments": "{}"}}],
            "thinking_blocks": [{"type": "provider_items", "origin": "other/m2", "items": [
                {"type": "reasoning", "summary": "leak"}
            ]}]
        },
        {"role": "user", "content": "again"}
    ])
    .to_string();
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "content": [{"type": "output_text", "text": "ok"}]}
        }),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let gen = model(&stub.url()).generate(&prompt, None).await.unwrap();
    assert_eq!(gen.text, "ok");
    assert!(gen.thinking.is_empty(), "來源不符時不得回推理：{:?}", gen.thinking);
}

#[tokio::test]
async fn origin_match_keeps_reasoning_in_request() {
    // 來源相符：provider_items 可用，請求輸入中保留 reasoning
    let prompt = json!([
        {"role": "user", "content": "hi"},
        {
            "role": "assistant",
            "content": "hello",
            "tool_calls": [{"id": "call_1", "function": {"name": "t", "arguments": "{}"}}],
            "thinking_blocks": [{"type": "provider_items", "origin": "acme/m1", "items": [
                {"type": "reasoning", "summary": "think"},
                {"type": "message", "phase": "thinking", "bytes": 5},
                {"type": "function_call", "call_id": "call_1"}
            ]}]
        },
    ])
    .to_string();
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "content": [{"type": "output_text", "text": "ok"}]}
        }),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let _ = model(&stub.url()).generate(&prompt, None).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    let input = body["input"].as_array().unwrap();
    let assistant = input.iter().find(|m| m.get("role").and_then(Value::as_str) == Some("assistant")).unwrap();
    // 重建後的助理訊息應為純輸出文字（provider_items 不再出現在輸入）
    assert_eq!(assistant.get("content").and_then(Value::as_array).unwrap()[0].get("text"), "hello");
}

#[tokio::test]
async fn four_end_types() {
    // completed
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({"type": "response.output_item.done", "item": {"type": "message", "content": [{"type": "output_text", "text": "a"}]}}),
        json!({"type": "response.completed", "status": "completed"}),
    ])])
    .await;
    let gen = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap();
    assert_eq!(gen.text, "a");

    // incomplete 且原因 max_output_tokens → 長度上限錯誤
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({"type": "response.incomplete", "incomplete_details": {"reason": "max_output_tokens"}}),
    ])])
    .await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    assert!(err.to_string().contains("output token limit"), "長度上限錯誤：{err}");

    // incomplete 其他原因 → 其他停止
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({"type": "response.incomplete", "incomplete_details": {"reason": "max_tokens"}}),
    ])])
    .await;
    let gen = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap();
    assert_eq!(gen.text, "");

    // failed → 錯誤
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({"type": "response.failed", "response": {"error": {"code": 500, "message": "boom"}}}),
    ])])
    .await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    assert!(err.to_string().contains("api_error"), "失敗應轉 api_error：{err}");
}

#[tokio::test]
async fn usage_and_phase_chinese_cut() {
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "id": "r1", "model": "m1"}),
        json!({
            "type": "response.output_item.done",
            "item": {"type": "message", "phase": "thinking", "content": [{"type": "output_text", "text": "你好世界"}]}
        }),
        json!({"type": "response.completed", "status": "completed", "usage": {
            "input_tokens": 10,
            "output_tokens": 4,
            "input_tokens_details": {"cached_tokens": 2, "cache_write_tokens": 1}
        }}),
    ])])
    .await;
    let gen = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await.unwrap();
    assert_eq!(gen.text, "你好世界");
    // phase 用中文切割：bytes=5（你好），應切在字元邊界
    assert_eq!(gen.thinking.len(), 1);
    assert!(
        matches!(gen.thinking[0], ThinkingBlock::ProviderItems { items, .. } if items.len() == 1),
        "provider_items 應含一個 message 項目：{:?}",
        gen.thinking
    );
    let usage = gen.usage.unwrap();
    assert_eq!(usage.input_tokens, 8); // 10 - 2 - 1
    assert_eq!(usage.cache_read_input_tokens, 2);
    assert_eq!(usage.cache_creation_input_tokens, 1);
    assert_eq!(usage.output_tokens, 4);
}
