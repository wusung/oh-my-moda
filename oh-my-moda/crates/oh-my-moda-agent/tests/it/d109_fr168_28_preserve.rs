//! D-109／REQ-168 FR-168-28、AC-168-37～39：斷線後保留已完成內容並繼續回合（agent 層）。
//!
//! 真的 `AnthropicModel` 對本機假端點；端點依腳本送 SSE 並中斷連線，模擬
//! 串流中斷。驗證保留內容寫入歷史、文字-only 自動續寫最多 3 次、互動模式只送 1 次。

use async_trait::async_trait;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder};
use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::Tool;
use oh_my_moda_config::settings::{PermissionMode, Settings};
use oh_my_moda_model::{AnthropicModel, RetryPolicy};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// 讀完一個 HTTP POST 請求：先讀標頭，再依 `content-length` 讀完本文。
/// 標頭結尾就回應會讓核心仍有未讀資料，關閉連線時系統送 RST，
/// 客戶端可能讀不到回應而多重試或遺失第一則回應（CI 上的時序失敗）。
async fn read_request(sock: &mut tokio::net::TcpStream) -> Option<String> {
    let (mut buf, mut tmp) = (Vec::new(), [0u8; 8192]);
    let (body_start, len) = loop {
        match sock.read(&mut tmp).await {
            Ok(0) => return None,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
                    let len = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .map(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(Some(0))?;
                    break (end + 4, len);
                }
            }
            Err(_) => return None,
        }
    };
    while buf.len() < body_start + len {
        match sock.read(&mut tmp).await {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

/// SSE：第一次連線送 `first` 後斷線（無 message_stop）；之後的連線送 `then`
/// 並正常結束（含 message_stop）。`seen` 紀錄每一則 POST 請求的原始本文。
async fn sse_disconnect_then_ok(
    first: &[Value],
    then: &[Value],
) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let first_events = first.to_vec();
    let then_events = then.to_vec();
    let state = Arc::new(Mutex::new(0usize));
    let state_clone = state.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let request_text = read_request(&mut sock).await.unwrap_or_default();
            // 只對 POST /v1/messages 計數：模型上限解析可能先送 GET /v1/models。
            let seq = if request_text.to_ascii_uppercase().starts_with("POST") {
                log.lock().unwrap().push(request_text);
                let mut state = state_clone.lock().unwrap();
                *state += 1;
                *state
            } else {
                let body = r#"{"data":[]}"#;
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all((head + body).as_bytes()).await;
                continue;
            };
            let mut sse = String::new();
            let events = if seq == 1 { &first_events } else { &then_events };
            for ev in events {
                sse.push_str(&format!("data: {}\n\n", ev));
            }
            if seq == 1 {
                // 連線中斷（無 message_stop）。
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    sse.len()
                );
                let _ = sock.write_all((head + &sse).as_bytes()).await;
                let _ = sock.shutdown().await;
            } else {
                sse.push_str("data: {\"type\":\"message_stop\"}\n\n");
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    sse.len()
                );
                let _ = sock.write_all((head + &sse).as_bytes()).await;
            }
        }
    });
    (url, seen)
}

/// SSE：第一次連線僅送部分文字（無 content_block_stop，視為 PartialText）
/// 後斷線；之後的連線送 `then` 並正常結束。用於驗證「無區塊完成的部分文字
/// 可重送，且被捨棄的部分文字不進入下一個請求」（AC-168-34 紅線）。
async fn sse_partial_then_ok(
    first: &[Value],
    then: &[Value],
) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let first_events = first.to_vec();
    let then_events = then.to_vec();
    let state = Arc::new(Mutex::new(0usize));
    let state_clone = state.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let request_text = read_request(&mut sock).await.unwrap_or_default();
            // 只對 POST /v1/messages 計數：模型上限解析可能先送 GET /v1/models。
            let seq = if request_text.to_ascii_uppercase().starts_with("POST") {
                log.lock().unwrap().push(request_text);
                let mut state = state_clone.lock().unwrap();
                *state += 1;
                *state
            } else {
                let body = r#"{"data":[]}"#;
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all((head + body).as_bytes()).await;
                continue;
            };
            let mut sse = String::new();
            let events = if seq == 1 { &first_events } else { &then_events };
            for ev in events {
                sse.push_str(&format!("data: {}\n\n", ev));
            }
            if seq == 1 {
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    sse.len()
                );
                let _ = sock.write_all((head + &sse).as_bytes()).await;
                let _ = sock.shutdown().await;
            } else {
                sse.push_str("data: {\"type\":\"message_stop\"}\n\n");
                let head = format!(
                    "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    sse.len()
                );
                let _ = sock.write_all((head + &sse).as_bytes()).await;
            }
        }
    });
    (url, seen)
}

/// SSE：每次連線都送 `events` 後斷線（模擬持續連線中斷）。
async fn sse_then_drop(events: &[Value]) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let events_clone = events.to_vec();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            if let Some(request_text) = read_request(&mut sock).await {
                if request_text.to_ascii_uppercase().starts_with("POST") {
                    log.lock().unwrap().push(request_text);
                }
            }
            let mut sse = String::new();
            for ev in &events_clone {
                sse.push_str(&format!("data: {}\n\n", ev));
            }
            let head = format!(
                "HTTP/1.1 200 X\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                sse.len()
            );
            let _ = sock.write_all((head + &sse).as_bytes()).await;
            let _ = sock.shutdown().await;
        }
    });
    (url, seen)
}

/// HTTP 401（非 SSE），用於驗證 run_streaming 只送 1 個請求即回錯誤。
async fn http_401() -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            if let Some(request_text) = read_request(&mut sock).await {
                if request_text.to_ascii_uppercase().starts_with("POST") {
                    log.lock().unwrap().push(request_text);
                }
            }
            let body = b"Unauthorized";
            let head = format!(
                "HTTP/1.1 401 X\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = sock.write_all((head + std::str::from_utf8(body).unwrap()).as_bytes()).await;
        }
    });
    (url, seen)
}

fn text_delta(t: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": t}})
}

fn text_block_start() -> Value {
    json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
}

fn content_block_stop(index: i64) -> Value {
    json!({"type": "content_block_stop", "index": index})
}

fn message_start() -> Value {
    json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}})
}

fn message_stop() -> Value {
    json!({"type": "message_stop"})
}

fn tool_use_start(id: &str, name: &str, index: i64) -> Value {
    json!({"type": "content_block_start", "index": index, "content_block": {"type": "tool_use", "id": id, "name": name, "input": {}}})
}

fn tool_use_stop(index: i64) -> Value {
    json!({"type": "content_block_stop", "index": index})
}

fn input_json_delta(partial: &str) -> Value {
    json!({"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": partial}})
}

/// 計算工具被呼叫次數的假工具。
struct CounterTool {
    name: String,
    calls: Arc<Mutex<usize>>,
}

#[async_trait]
impl Tool for CounterTool {
    fn name(&self) -> String {
        self.name.clone()
    }
    fn description(&self) -> String {
        "counter".into()
    }
    async fn invoke(&self, _args: Value) -> anyhow::Result<Value> {
        *self.calls.lock().unwrap() += 1;
        Ok(json!({"result": "ok"}))
    }
    fn as_any(&self) -> &(dyn std::any::Any + 'static) {
        self
    }
}

async fn make_loop(url: String, tool_events_visible: bool) -> AgenticLoop {
    let model = AnthropicModel::new(url, Some("test-key".into()), "primary".into())
        .with_retry_policy(RetryPolicy { base_delay: Duration::ZERO, ..RetryPolicy::default() });
    let mut settings = Settings::default();
    settings.model.name = "primary".into();
    settings.permissions.mode = PermissionMode::BypassPermissions;
    let mut loop_ = AgenticLoop::new(Arc::new(model), HashMap::new(), Arc::new(settings));
    loop_.render_tool_events = tool_events_visible;
    loop_
}

/// 解析擷取到的 HTTP POST 本文，取出 `messages` 陣列。
/// `body` 可能包含 HTTP 標頭，只解析 `\r\n\r\n` 之後的 JSON 本文。
fn request_messages(body: &str) -> Vec<Value> {
    let json_body = body.split("\r\n\r\n").nth(1).unwrap_or(body);
    let value: Value = serde_json::from_str(json_body).unwrap_or_default();
    value
        .get("messages")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// 從 messages 陣列找 role 為 assistant 的文字區塊內容。
fn assistant_text_contents(messages: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for m in messages {
        if m.get("role").and_then(Value::as_str) != Some("assistant") {
            continue;
        }
        if let Some(content) = m.get("content").and_then(Value::as_array) {
            for b in content {
                if b.get("type").and_then(Value::as_str) == Some("text") {
                    if let Some(t) = b.get("text").and_then(Value::as_str) {
                        out.push(t.to_string());
                    }
                }
            }
        }
    }
    out
}

/// 從 messages 陣列找 role 為 user 的文字區塊內容。
fn user_text_contents(messages: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for m in messages {
        if m.get("role").and_then(Value::as_str) != Some("user") {
            continue;
        }
        if let Some(content) = m.get("content").and_then(Value::as_array) {
            for b in content {
                if b.get("type").and_then(Value::as_str) == Some("text") {
                    if let Some(t) = b.get("text").and_then(Value::as_str) {
                        out.push(t.to_string());
                    }
                }
            }
        }
    }
    out
}

/// AC-168-38：互動模式只送 1 個請求，文字在歷史中，有通知。
#[tokio::test]
async fn ac38_interactive_one_request_then_notify() {
    let (url, seen) = sse_then_drop(&[
        message_start(),
        text_block_start(),
        text_delta("partial text"),
        content_block_stop(0),
    ])
    .await;
    let mut loop_ = make_loop(url, true).await;
    let dir = TempDir::new().unwrap();
    loop_.history_recorder = Some(HistoryRecorder::open(dir.path().join("s.messages.jsonl"), vec![]));

    let result = loop_.run("hi".into(), None).await;
    assert!(result.is_ok(), "互動模式應正常結束：{result:?}");
    // 只送 1 個請求（不自動續寫）。
    let sent = seen.lock().unwrap().len();
    assert_eq!(sent, 1, "互動模式應只送 1 個請求，實際 {sent}");
    // 文字寫入歷史（role 為 assistant）。
    let entries = loop_.history_recorder.as_ref().unwrap().snapshot();
    assert!(
        entries.iter().any(|e| matches!(e, HistoryEntry::Assistant { text, .. } if text == "partial text")),
        "歷史應含保留的助手文字"
    );
    // 顯示通知（通知不寫進歷史，故出現在回傳值中）。
    let out = result.unwrap();
    assert!(out.contains("partial text"), "輸出應含保留文字：{out:?}");
    assert!(
        out.contains("Connection lost mid-response"),
        "輸出應顯示斷線通知：{out:?}"
    );
}

/// AC-168-39：`-p` 斷線後下一次成功，以成功結束、沒有通知，第二個請求含斷線前的
/// 文字（以 assistant 角色）與續寫訊息。
#[tokio::test]
async fn ac39_p_disconnect_then_success() {
    // 第一次斷線（partial text A，已完成區塊 → 保留），第二次正常結束（text B）。
    let (url, seen) = sse_disconnect_then_ok(
        &[
            message_start(),
            text_block_start(),
            text_delta("partial text A"),
            content_block_stop(0),
        ],
        &[
            message_start(),
            text_block_start(),
            text_delta("text B"),
            content_block_stop(0),
        ],
    )
    .await;

    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("hi".into(), None).await;
    assert!(result.is_ok(), "下一次成功應以成功結束：{result:?}");
    let out = result.unwrap();
    assert_eq!(out, "text B", "成功時輸出應為第二次內容：{out:?}");
    assert!(
        !out.contains("Connection lost"),
        "成功結束不應含斷線通知：{out:?}"
    );
    // 共送 2 個請求（原請求＋1 次續寫）。
    let sent = seen.lock().unwrap().len();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
    // 第二個請求：以 JSON 解析，逐則斷言角色與內容。
    let bodies = seen.lock().unwrap().clone();
    let second = bodies.last().cloned().unwrap_or_default();
    let messages = request_messages(&second);
    let assistant_texts = assistant_text_contents(&messages);
    let user_texts = user_text_contents(&messages);
    assert!(
        assistant_texts.iter().any(|t| t == "partial text A"),
        "第二個請求應以 assistant 角色含斷線前文字：{second}"
    );
    assert!(
        user_texts.iter().any(|t| t == "continue"),
        "第二個請求應含續寫訊息 continue：{second}"
    );
}

/// AC-168-39（續）：`-p` 持續中斷，共送 4 個請求（原請求＋3 次續寫）後回錯誤。
#[tokio::test]
async fn ac39_p_continues_three_times_then_error() {
    // 每次請求都：完成的文字區塊後斷線（沒有 message_stop）
    let (url, seen) = sse_then_drop(&[
        message_start(),
        text_block_start(),
        text_delta("partial text"),
        content_block_stop(0),
    ])
    .await;

    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("hi".into(), None).await;
    assert!(result.is_err(), "-p 持續中斷應回錯誤：{result:?}");
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("API Error"), "錯誤應包含通知文字：{msg}");
    assert!(
        msg.contains("The response above may be incomplete"),
        "錯誤應包含 incomplete 說明：{msg}"
    );
    // 共送 4 個請求（原請求＋3 次續寫）
    let sent = seen.lock().unwrap().len();
    assert_eq!(sent, 4, "應共送 4 個請求，實際 {sent}");
}

/// AC-168-37：完成的工具執行 1 次，未完成的不執行；下一個請求含完成工具的結果。
#[tokio::test]
async fn ac37_completed_tool_executed_once() {
    let t1_calls = Arc::new(Mutex::new(0usize));
    let t2_calls = Arc::new(Mutex::new(0usize));
    let t1_calls_clone = t1_calls.clone();
    let t2_calls_clone = t2_calls.clone();
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([
        ("bash".into(), Arc::new(CounterTool { name: "bash".into(), calls: t1_calls }) as Arc<dyn Tool>),
        ("echo".into(), Arc::new(CounterTool { name: "echo".into(), calls: t2_calls }) as Arc<dyn Tool>),
    ]);

    // 第一次：bash 完成（index 0），echo 部分輸入（index 1），然後斷線。
    // 第二次：正常結束。
    let (url, seen) = sse_disconnect_then_ok(
        &[
            message_start(),
            tool_use_start("id1", "bash", 0),
            tool_use_stop(0), // bash 完成 → completed_blocks={0}，僅 bash 被保留
            tool_use_start("id2", "echo", 1),
            input_json_delta("{\"cmd\": \"echo hi\"}"), // echo 未完成，不予保留
        ],
        &[
            message_start(),
            text_block_start(),
            text_delta("done"),
            content_block_stop(0),
        ],
    )
    .await;

    let mut loop_ = make_loop(url, false).await;
    // 註冊工具（replace the empty tool map).
    loop_.tools = tools;
    let result = loop_.run("run a tool".into(), None).await;
    assert!(result.is_ok(), "第二次正常結束應成功：{result:?}");
    // 完成的工具恰好執行 1 次。
    let t1_n = *t1_calls_clone.lock().unwrap();
    assert_eq!(t1_n, 1, "完成的工具 bash 應執行 1 次，實際 {t1_n}");
    // 未完成的工具不執行。
    let t2_n = *t2_calls_clone.lock().unwrap();
    assert_eq!(t2_n, 0, "未完成的工具 echo 不應執行，實際 {t2_n}");
    // 共送 2 個請求（原請求＋第二次正常結束）。
    let sent = seen.lock().unwrap().len();
    assert_eq!(sent, 2, "應共送 2 個請求，實際 {sent}");
    // 第二個請求含完成工具 bash 的結果（tool_result）。
    let bodies = seen.lock().unwrap().clone();
    let second = bodies.last().cloned().unwrap_or_default();
    assert!(
        second.contains("\"id1\"") && second.contains("tool_result"),
        "第二個請求應含完成工具的結果：{second}"
    );
}

/// 紅線：無區塊完成的部分文字斷線後重送，被捨棄的部分文字不進入下一個請求
/// 與 session 檔（AC-168-34）。
#[tokio::test]
async fn ac34_partial_text_abandoned_not_in_retry() {
    // 第一次：只送部分文字（無 content_block_stop）→ PartialText，連線中斷可重送；
    // 第二次：正常結束。
    let (url, seen) = sse_partial_then_ok(
        &[message_start(), text_block_start(), text_delta("abandoned partial")],
        &[message_start(), text_block_start(), text_delta("text B"), content_block_stop(0)],
    )
    .await;

    let mut loop_ = make_loop(url, false).await;
    let dir = TempDir::new().unwrap();
    loop_.history_recorder = Some(HistoryRecorder::open(dir.path().join("s.messages.jsonl"), vec![]));

    let result = loop_.run("hi".into(), None).await;
    assert!(result.is_ok(), "重送後應成功：{result:?}");
    let out = result.unwrap();
    assert_eq!(out, "text B", "輸出應為第二次內容：{out:?}");
    // 共送 2 個請求（原請求＋重試）。
    let bodies = seen.lock().unwrap().clone();
    assert_eq!(bodies.len(), 2, "應共送 2 個請求，實際 {:?}", bodies);
    // 重試的請求不得含被捨棄的部分文字。
    let retry = bodies.get(1).cloned().unwrap_or_default();
    assert!(
        !retry.contains("abandoned partial"),
        "重試請求不得含被捨棄的部分文字：{retry}"
    );
    // session 檔不得含被捨棄的部分文字。
    let entries = loop_.history_recorder.as_ref().unwrap().snapshot();
    assert!(
        !entries.iter().any(|e| matches!(e, HistoryEntry::Assistant { text, .. } if text.contains("abandoned partial"))),
        "session 檔不得含被捨棄的部分文字"
    );
}

/// 只剩 thinking 時（無文字、無完成的 tool_use）：不寫入空的 assistant 訊息。
#[tokio::test]
async fn thinking_only_no_empty_assistant() {
    let (url, _seen) = sse_then_drop(&[
        message_start(),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "hmm"}}),
        json!({"type": "content_block_stop", "index": 0}),
    ])
    .await;
    let mut loop_ = make_loop(url, false).await;
    let result = loop_.run("think".into(), None).await;
    // thinking 已完成，text 為空，不應寫入空的 assistant 訊息
    assert!(result.is_err(), "text 為空的保留內容應回錯誤：{result:?}");
}

/// AC-168-36 相關：`run_streaming` 遇到 401：只送 1 個請求並回傳錯誤。
#[tokio::test]
async fn run_streaming_401_one_request_then_error() {
    let (url, seen) = http_401().await;
    let mut loop_ = make_loop(url, false).await;
    let result = loop_
        .run_streaming("hi".into(), None, |_| Box::pin(async {}))
        .await;
    assert!(result.is_err(), "401 應回錯誤：{result:?}");
    let sent = seen.lock().unwrap().len();
    assert_eq!(sent, 1, "run_streaming 遇到 401 應只送 1 個請求，實際 {sent}");
}

/// 遠端控制（回呼層）：斷線保留時，`run_streaming` 送出的回呼內容含文字與通知，
/// 且通知不以 `\0` 開頭（遠端控制的 `stream_reply` 會捨棄 `\0` 開頭的內容）。
#[tokio::test]
async fn remote_streaming_chunks_carry_text_and_notice() {
    let (url, _seen) = sse_then_drop(&[
        message_start(),
        text_block_start(),
        text_delta("partial text"),
        content_block_stop(0),
    ])
    .await;
    let mut loop_ = make_loop(url, true).await;
    let chunks: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&chunks);
    let result = loop_
        .run_streaming("hi".into(), None, move |chunk: String| {
            let sink = Arc::clone(&sink);
            Box::pin(async move {
                sink.lock().unwrap().push(chunk);
            })
        })
        .await;
    assert!(result.is_ok(), "{result:?}");
    let got = chunks.lock().unwrap().clone();
    assert!(got.iter().any(|c| c.contains("partial text")), "應送出保留的文字：{got:?}");
    assert!(got.iter().any(|c| c.contains("Connection lost mid-response")), "應送出斷線通知：{got:?}");
    assert!(got.iter().all(|c| !c.starts_with('\0')), "通知不得以 \\0 開頭：{got:?}");
}
