//! SA-365 Responses API 整合測試：以本機 stub 驗證 `ChatCompletionsModel` 以
//! `Protocol::Responses` 送 `POST {base_url}/responses` 並解碼串流。
//! 事件格式與資料全來自 `/tmp/lead-365r2/samples/`（OpenAI 官方格式），
//! 複製至 `tests/fixtures/sa365/`，以 `include_str!` 讀取，不另行編造格式。

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use serde_json::{Value, json};
use oh_my_moda_model::chat_completions::{ChatCompletionsModel, ChatConfig, ExtraHeaders};
use oh_my_moda_model::chat_completions::config::MaxTokensField;
use oh_my_moda_model::chat_completions::protocol::Protocol;
use oh_my_moda_model::retry::RetryTimer;
use oh_my_moda_model::thinking::ThinkingBlock;
use oh_my_moda_model::stop_reason::StopReason;
use oh_my_moda_model::traits::Model;

const VERSION: &str = "9.8.7-test";
const FAKE_KEY: &str = "fake-key-7f3a9c";

const TOOLS_FIXTURE: &str = include_str!("../fixtures/sa365/tools.jsonl");
const ENDINGS_FIXTURE: &str = include_str!("../fixtures/sa365/endings.jsonl");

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

/// 將 JSONL 文字轉成 `Act::Sse`（每非空行一個 JSON 事件）。
fn sse_from_jsonl(text: &str) -> Act {
    let events: Vec<Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    Act::Sse(events)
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

fn config_with(base_url: &str, reasoning_summary: bool, effort: Option<&str>) -> ChatConfig {
    let mut c = config(base_url);
    c.reasoning_summary = reasoning_summary;
    c.effort = effort.map(|s| s.to_string());
    c.effort_levels = effort.map(|_| vec!["low".into(), "medium".into(), "high".into()]).unwrap_or_default();
    c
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
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    assert_eq!(generated.text, "我先查天氣");
}

#[tokio::test]
async fn tool_calls_emitted() {
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let tools = vec![json!({"name": "get_weather", "input_schema": {"type": "object"}})];
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "call it"}]).to_string(), Some(tools))
        .await
        .unwrap();
    assert_eq!(generated.text, "我先查天氣");
    assert_eq!(generated.tool_calls.len(), 1);
    assert_eq!(generated.tool_calls[0].id, "call_1");
    assert_eq!(generated.tool_calls[0].name, "get_weather");
    // 參數恰為 {"city":"Paris"}（arguments 是字串，直接 as_str，不多一層引號）
    assert_eq!(generated.tool_calls[0].args, json!({"city": "Paris"}));
}

#[tokio::test]
async fn reasoning_round_trip() {
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    assert_eq!(generated.text, "我先查天氣");
    // thinking：一個 Thinking（推理摘要）加一個 ProviderItems
    assert_eq!(generated.thinking.len(), 2);
    let _ = generated
        .thinking
        .iter()
        .find_map(|b| match b {
            ThinkingBlock::ProviderItems { origin, items }
                if origin.as_str() == "acme/m1" && items.len() == 3 =>
            {
                Some(items.clone())
            }
            _ => None,
        })
        .expect("provider_items 應含三項");
    // Debug 不得印出項目內容（含 encrypted_content）
    let s = format!("{:?}", generated.thinking);
    assert!(!s.contains("ENC-SENTINEL-1"), "Debug 不得印出項目內容：{s}");
}

#[tokio::test]
async fn usage_and_phase() {
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    let usage = generated.usage.unwrap();
    // input_tokens = 100 - 30 - 20 = 50
    assert_eq!(usage.input_tokens, 50);
    assert_eq!(usage.cache_read_input_tokens, 30);
    assert_eq!(usage.cache_creation_input_tokens, 20);
    // 1 小時 5（ttl_12h）、5 分鐘 15（20-5）
    assert_eq!(usage.cache_creation.ephemeral_1h_input_tokens, 5);
    assert_eq!(usage.cache_creation.ephemeral_5m_input_tokens, 15);
    assert_eq!(usage.output_tokens, 40);
    // message 帶 phase=commentary，在 provider_items 中（thinking：Thinking + ProviderItems）
    assert_eq!(generated.thinking.len(), 2);
    let items = generated
        .thinking
        .iter()
        .find_map(|b| match b {
            ThinkingBlock::ProviderItems { items, .. } if !items.is_empty() => Some(items.clone()),
            _ => None,
        })
        .expect("應有 ProviderItems");
    let msg = &items[1];
    assert_eq!(msg.get("type").and_then(Value::as_str), Some("message"));
    assert_eq!(msg.get("phase").and_then(Value::as_str), Some("commentary"));
    assert_eq!(msg.get("bytes").and_then(Value::as_u64), Some(15));
}

#[tokio::test]
async fn second_request_sends_provider_items() {
    // 第一輪：取得 Generation（含 provider_items）。
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated1 = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();

    // 手動把第一輪的 thinking 組成第二輪的 assistant 訊息（等同 thinking::attach）。
    let mut assistant = serde_json::Map::new();
    assistant.insert("role".into(), json!("assistant"));
    assistant.insert("content".into(), json!("我先查天氣"));
    let tc: Value = json!(generated1.tool_calls.iter().map(|tc| {
        json!({"id": tc.id, "type": "function", "function": {"name": tc.name, "arguments": tc.args}})
    }).collect::<Vec<_>>());
    assistant.insert("tool_calls".into(), tc);
    let replay: Vec<Value> = generated1
        .thinking
        .iter()
        .filter(|b| !b.is_blank())
        .map(|b| json!(b))
        .collect();
    assistant.insert("thinking_blocks".into(), Value::Array(replay));

    let prompt2 = json!([
        {"role": "user", "content": "hi"},
        Value::Object(assistant),
        {"role": "tool", "tool_call_id": "call_1", "content": "晴朗"}
    ])
    .to_string();

    let stub2 = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let _ = model(&stub2.url()).generate(&prompt2, None).await;
    let body: Value = serde_json::from_str(&stub2.records()[0].body).unwrap();
    let input = body["input"].as_array().unwrap();

    // Responses 的 input 是平的清單，長度恰為 5：user, reasoning, message, function_call, function_call_output
    assert_eq!(input.len(), 5);
    // input[0] = user
    assert_eq!(input[0].get("role").and_then(Value::as_str), Some("user"));
    // input[1] = reasoning（與範例的 item 相同，含 encrypted_content）
    let reasoning_item = serde_json::from_str::<Value>(
        TOOLS_FIXTURE
            .lines()
            .find(|l| {
                l.contains("\"type\":\"response.output_item.done\"")
                    && l.contains("\"type\":\"reasoning\"")
            })
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        input[1],
        reasoning_item.get("item").unwrap().clone()
    );
    // input[2] = message：我先查天氣，phase=commentary
    assert_eq!(input[2].get("type").and_then(Value::as_str), Some("message"));
    assert_eq!(input[2].get("role").and_then(Value::as_str), Some("assistant"));
    assert_eq!(
        input[2].get("content").and_then(Value::as_array).unwrap()[0]
            .get("text")
            .and_then(Value::as_str),
        Some("我先查天氣")
    );
    assert_eq!(input[2].get("phase").and_then(Value::as_str), Some("commentary"));
    // input[3] = function_call：call_id=call_1，name=get_weather，參數不重複引號
    assert_eq!(input[3].get("type").and_then(Value::as_str), Some("function_call"));
    assert_eq!(input[3].get("call_id").and_then(Value::as_str), Some("call_1"));
    assert_eq!(input[3].get("name").and_then(Value::as_str), Some("get_weather"));
    assert_eq!(input[3].get("arguments").and_then(Value::as_str), Some("{\"city\":\"Paris\"}"));
    // input[4] = function_call_output（工具結果）
    assert_eq!(input[4].get("type").and_then(Value::as_str), Some("function_call_output"));
    assert_eq!(input[4].get("call_id").and_then(Value::as_str), Some("call_1"));
    assert_eq!(input[4].get("output").and_then(Value::as_str), Some("晴朗"));
}

#[tokio::test]
async fn origin_mismatch_no_reasoning_in_request() {
    // 來源不符：provider_items 不可用，請求不得含 reasoning 也不得含 ENC-SENTINEL-1。
    let events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated1 = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();

    // 組裝第二輪的 assistant 訊息（換 model → origin 變成 acme/m2，與 provider_items 的 acme/m1 不符）。
    let mut assistant = serde_json::Map::new();
    assistant.insert("role".into(), json!("assistant"));
    assistant.insert("content".into(), json!("我先查天氣"));
    let tc: Value = json!(generated1.tool_calls.iter().map(|tc| {
        json!({"id": tc.id, "type": "function", "function": {"name": tc.name, "arguments": tc.args}})
    }).collect::<Vec<_>>());
    assistant.insert("tool_calls".into(), tc);
    let replay: Vec<Value> = generated1
        .thinking
        .iter()
        .filter(|b| !b.is_blank())
        .map(|b| json!(b))
        .collect();
    assistant.insert("thinking_blocks".into(), Value::Array(replay));

    let prompt2 = json!([
        {"role": "user", "content": "hi"},
        Value::Object(assistant),
    ])
    .to_string();

    // 先啟動 stub，再用 stub.url() 建立設定。
    let stub2 = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    // 換 model 為 m2
    let mut cfg = config(&stub2.url());
    cfg.model = "m2".into();
    let model2 = ChatCompletionsModel::new(
        cfg,
        Some(Arc::new(move || Ok(Some(FAKE_KEY.to_string())))),
    )
    .with_retry_timer(Arc::new(NoWait));

    let _ = model2.generate(&prompt2, None).await;
    let body_str = stub2.records()[0].body.clone();
    // 文字與工具仍在（plain 路徑），但不漏 ENC-SENTINEL-1
    assert!(body_str.contains("我先查天氣"));
    assert!(!body_str.contains("ENC-SENTINEL-1"), "來源不符不得洩漏加密內容：{body_str}");
    let body: Value = serde_json::from_str(&body_str).unwrap();
    let input = body["input"].as_array().unwrap();

    // Responses 的 input 是平的清單，沒有任何 reasoning 類型的項目
    assert!(
        input
            .iter()
            .all(|c| c.get("type").and_then(Value::as_str) != Some("reasoning")),
        "來源不符不得包含 reasoning：{input:?}"
    );
    // 文字與 call_1 仍在
    assert!(body_str.contains("call_1"));
}

#[tokio::test]
async fn four_end_types() {
    // completed（含工具）：只有 completed 有工具呼叫與 ProviderItems。
    let tools_events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let stub = start_stub(vec![Act::Sse(tools_events)]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "我先查天氣");
    assert_eq!(generated.tool_calls.len(), 1);
    // thinking：一個 Thinking（推理摘要）加一個 ProviderItems
    assert_eq!(generated.thinking.len(), 2);

    // incomplete（max_output_tokens）：長度上限錯誤，不送工具。
    let created = json!({"type": "response.created", "response": {"id": "resp_1", "object": "response", "status": "in_progress", "model": "m1", "output": [], "usage": null}});
    let inc_max: Vec<Value> = vec![
        created.clone(),
        serde_json::from_str(ENDINGS_FIXTURE.lines().next().unwrap()).unwrap(),
    ];
    let stub = start_stub(vec![Act::Sse(inc_max)]).await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    assert!(err.to_string().contains("output token limit"), "長度上限錯誤：{err}");

    // incomplete（content_filter）：停止原因 refusal，不送工具，不報錯。
    let inc_filter: Vec<Value> = vec![
        created.clone(),
        serde_json::from_str(ENDINGS_FIXTURE.lines().nth(1).unwrap()).unwrap(),
    ];
    let stub = start_stub(vec![Act::Sse(inc_filter)]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "");
    assert_eq!(generated.tool_calls.len(), 0);

    // failed：錯誤（重試耗盡）。
    let failed: Vec<Value> = vec![
        created.clone(),
        serde_json::from_str(ENDINGS_FIXTURE.lines().nth(2).unwrap()).unwrap(),
    ];
    let stub = start_stub(vec![Act::Sse(failed); 12]).await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    let s = format!("{err:#}");
    assert!(s.contains("api_error"), "失敗應轉 api_error：{s}");

    // 沒有結束事件就斷線：上層會回錯誤（重試耗盡）。
    let stub = start_stub(vec![Act::Sse(vec![created.clone()]); 12]).await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    let s = format!("{err:#}");
    assert!(
        s.contains("stream ended before message_stop"),
        "斷線錯誤：{s}"
    );
}

#[tokio::test]
async fn done_only_and_delta_done_no_dup() {
    // 只有 done、沒有 delta 的項目仍有文字。
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "response": {"id": "r1", "model": "m1", "status": "in_progress", "output": [], "usage": null}}),
        json!({
            "type": "response.output_item.done",
            "output_index": 0,
            "item": {"type": "message", "content": [{"type": "output_text", "text": "hello"}]}
        }),
        json!({"type": "response.completed", "response": {"id": "r1", "model": "m1", "status": "completed", "output": [], "usage": null}}),
    ])]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "hello");

    // 兩者都有時文字不重複：delta "a"，done 給 "ab" → 只送 "a"。
    let stub = start_stub(vec![Act::Sse(vec![
        json!({"type": "response.created", "response": {"id": "r1", "model": "m1", "status": "in_progress", "output": [], "usage": null}}),
        json!({"type": "response.output_text.delta", "output_index": 0, "delta": "a"}),
        json!({
            "type": "response.output_item.done",
            "output_index": 0,
            "item": {"type": "message", "content": [{"type": "output_text", "text": "ab"}]}
        }),
        json!({"type": "response.completed", "response": {"id": "r1", "model": "m1", "status": "completed", "output": [], "usage": null}}),
    ])]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "a");
}

#[tokio::test]
async fn whole_json_and_refusal_and_top_level_error() {
    // 整份 JSON 回應（object=="response"，忽略 stream: true）。
    let stub = start_stub(vec![Act::Http(200, Vec::new(), json!({
        "object": "response",
        "id": "r1",
        "model": "m1",
        "status": "completed",
        "output": [
            {"type": "message", "content": [{"type": "output_text", "text": "整份 JSON"}]}
        ],
        "usage": {"input_tokens": 5, "output_tokens": 2}
    }).to_string())]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "整份 JSON");

    // 拒絕：response.refusal.delta 當作文字，停止原因 refusal。
    let mut refusal_events: Vec<Value> = ENDINGS_FIXTURE.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|v: &Value| v.get("type").and_then(|t| t.as_str()) == Some("response.refusal.delta"))
        .collect();
    refusal_events.push(json!({"type": "response.completed", "response": {"id": "r1", "model": "m1", "status": "completed", "output": [], "usage": null}}));
    let stub = start_stub(vec![Act::Sse(refusal_events)]).await;
    let generated = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap();
    assert_eq!(generated.text, "I cannot help with that");
    assert!(generated.tool_calls.is_empty(), "拒絕時不應有工具呼叫：{:?}", generated.tool_calls);
    assert_eq!(
        generated.usage.as_ref().unwrap().stop_reason,
        Some(StopReason::Refusal),
        "拒絕的停止原因應為 refusal：{:?}",
        generated.usage
    );

    // 最上層 error 事件（code/message 在事件最上層）：rate_limit_exceeded → rate_limit_error。
    let err_events: Vec<Value> = ENDINGS_FIXTURE.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|v: &Value| v.get("type").and_then(|t| t.as_str()) == Some("error"))
        .collect();
    let stub = start_stub(vec![Act::Sse(err_events); 12]).await;
    let err = model(&stub.url()).generate(&json!([{"role": "user", "content": "x"}]).to_string(), None).await.unwrap_err();
    let s = format!("{err:#}");
    assert!(s.contains("rate_limit_error"), "須轉 rate_limit_error：{s}");
}

#[tokio::test]
async fn request_image() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let prompt = json!([{
        "role": "user",
        "content": [
            {"type": "text", "text": "看圖"},
            {"type": "image_url", "image_url": {"url": "https://example.com/a.png"}}
        ]
    }]).to_string();
    let _ = model(&stub.url()).generate(&prompt, None).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    let input = body["input"].as_array().unwrap();
    let user_content = input[0].get("content").and_then(Value::as_array).unwrap();
    assert_eq!(user_content[1].get("type").and_then(Value::as_str), Some("input_image"));
    assert_eq!(
        user_content[1].get("image_url").and_then(Value::as_str),
        Some("https://example.com/a.png")
    );
}

#[tokio::test]
async fn request_only_reasoning_summary() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let cfg = config_with(&stub.url(), true, None);
    let m = ChatCompletionsModel::new(
        cfg,
        Some(Arc::new(move || Ok(Some(FAKE_KEY.to_string())))),
    )
    .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    assert_eq!(body["reasoning"], json!({"summary": "auto"}));
    assert!(body.get("effort").is_none());
}

#[tokio::test]
async fn request_only_effort() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let cfg = config_with(&stub.url(), false, Some("medium"));
    let m = ChatCompletionsModel::new(
        cfg,
        Some(Arc::new(move || Ok(Some(FAKE_KEY.to_string())))),
    )
    .with_retry_timer(Arc::new(NoWait));
    let _ = m.generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    assert_eq!(body["reasoning"], json!({"effort": "medium"}));
    assert!(body.get("summary").is_none());
}

#[tokio::test]
async fn request_tool_without_description() {
    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let tools = vec![json!({"name": "no_desc", "input_schema": {"type": "object"}})];
    let _ = model(&stub.url()).generate(&json!([{"role": "user", "content": "hi"}]).to_string(), Some(tools)).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    let tools_body = body["tools"].as_array().unwrap();
    assert!(tools_body[0].get("description").is_none(), "無說明時不得送 null：{body}");
}

#[tokio::test]
async fn completed_with_full_output_no_duplicate_tools() {
    // C.2：依序送 TOOLS_FIXTURE 的全部事件，只把最後一個 response.completed 的
    // response.output 換成 done_items，確認工具不會重複登記（對 0dd8674fa 的寫法會失敗）。
    let done_items: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|ev| ev.get("type").and_then(Value::as_str) == Some("response.output_item.done"))
        .filter_map(|ev| ev.get("item").cloned())
        .collect();

    let mut events: Vec<Value> = TOOLS_FIXTURE
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    // 把最後一個 response.completed 的 response.output 換成 done_items
    if let Some(last) = events.last_mut() {
        if let Some(resp) = last.get_mut("response") {
            resp["output"] = json!(done_items);
        }
    }

    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "hi"}]).to_string(), None)
        .await
        .unwrap();
    assert_eq!(generated.text, "我先查天氣");
    assert_eq!(generated.tool_calls.len(), 1);
    assert_eq!(generated.tool_calls[0].id, "call_1");
    assert_eq!(generated.tool_calls[0].args, json!({"city": "Paris"}));
    // thinking：一個 Thinking 加一個 ProviderItems
    assert_eq!(generated.thinking.len(), 2);
    let provider_items = generated
        .thinking
        .iter()
        .find_map(|b| match b {
            ThinkingBlock::ProviderItems { items, .. } if !items.is_empty() => Some(items.clone()),
            _ => None,
        })
        .expect("應有 ProviderItems");
    assert_eq!(provider_items.len(), 3, "provider_items 應恰好 3 項：{provider_items:?}");
}

#[tokio::test]
async fn two_tools_first_args_empty_not_leaked() {
    // C.5：兩個工具，第一個參數為空字串、第二個有參數；
    // 第一個不得帶到第二個的參數。
    let events: Vec<Value> = vec![
        json!({"type": "response.created", "response": {"id": "r1", "model": "m1", "status": "in_progress", "output": [], "usage": null}}),
        json!({
            "type": "response.output_item.added",
            "output_index": 0,
            "item": {"type": "function_call", "id": "fc_a", "call_id": "call_a", "name": "tool_a", "arguments": ""}
        }),
        json!({
            "type": "response.output_item.added",
            "output_index": 1,
            "item": {"type": "function_call", "id": "fc_b", "call_id": "call_b", "name": "tool_b", "arguments": ""}
        }),
        json!({
            "type": "response.function_call_arguments.delta",
            "output_index": 1,
            "delta": "{\"x\":1}"
        }),
        json!({
            "type": "response.output_item.done",
            "output_index": 0,
            "item": {"type": "function_call", "id": "fc_a", "call_id": "call_a", "name": "tool_a", "arguments": "", "status": "completed"}
        }),
        json!({
            "type": "response.output_item.done",
            "output_index": 1,
            "item": {"type": "function_call", "id": "fc_b", "call_id": "call_b", "name": "tool_b", "arguments": "{\"x\":1}", "status": "completed"}
        }),
        json!({"type": "response.completed", "response": {"id": "r1", "model": "m1", "status": "completed", "output": [], "usage": null}}),
    ];
    let tools = vec![
        json!({"name": "tool_a", "input_schema": {"type": "object"}}),
        json!({"name": "tool_b", "input_schema": {"type": "object"}}),
    ];
    let stub = start_stub(vec![Act::Sse(events)]).await;
    let generated = model(&stub.url())
        .generate(&json!([{"role": "user", "content": "call both"}]).to_string(), Some(tools))
        .await
        .unwrap();
    assert_eq!(generated.tool_calls.len(), 2);
    // 第一個工具參數為空
    assert_eq!(generated.tool_calls[0].id, "call_a");
    assert_eq!(generated.tool_calls[0].args, json!({}));
    // 第二個工具參數為 {"x":1}
    assert_eq!(generated.tool_calls[1].id, "call_b");
    assert_eq!(generated.tool_calls[1].args, json!({"x": 1}));
}

#[tokio::test]
async fn request_corrupted_bytes_not_usable() {
    // 損壞的 bytes（極大值）：provider_items 不可用，plain 路徑，不回推理。
    let mut assistant = serde_json::Map::new();
    assistant.insert("role".into(), json!("assistant"));
    assistant.insert("content".into(), json!("你好世界"));
    assistant.insert("thinking_blocks".into(), json!([{
        "type": "provider_items",
        "origin": "acme/m1",
        "items": [
            {"type": "message", "phase": "thinking", "bytes": 99999}
        ]
    }]));
    let prompt = json!([
        {"role": "user", "content": "hi"},
        Value::Object(assistant),
    ]).to_string();

    let stub = start_stub(vec![Act::Http(200, Vec::new(), "{}".to_string())]).await;
    let _ = model(&stub.url()).generate(&prompt, None).await;
    let body: Value = serde_json::from_str(&stub.records()[0].body).unwrap();
    let input = body["input"].as_array().unwrap();
    // input 是平的清單：input[0] = user，input[1] = assistant（plain 路徑），沒有 reasoning
    assert_eq!(input[0].get("type").and_then(Value::as_str), Some("message"));
    assert_eq!(input[0].get("role").and_then(Value::as_str), Some("user"));
    assert_eq!(input[1].get("type").and_then(Value::as_str), Some("message"));
    assert_eq!(input[1].get("role").and_then(Value::as_str), Some("assistant"));
    assert_eq!(
        input[1].get("content").and_then(Value::as_array).unwrap()[0]
            .get("text")
            .and_then(Value::as_str),
        Some("你好世界")
    );
    assert!(
        input
            .iter()
            .all(|c| c.get("type").and_then(Value::as_str) != Some("reasoning")),
        "損壞 bytes 不得包含 reasoning：{input:?}"
    );
}
