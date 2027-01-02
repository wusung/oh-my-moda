//! D-438：供應商送來過大的回應時結束讀取，不重試，錯誤訊息不含回應內容。

use oh_my_moda_model::chat_completions::config::MaxTokensField;
use oh_my_moda_model::chat_completions::protocol::Protocol;
use oh_my_moda_model::chat_completions::{ChatCompletionsModel, ChatConfig, ExtraHeaders};
use oh_my_moda_model::error::http_status_of;
use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const MARK: &str = "D438-MARK ";
const NINE_MIB: usize = 9 << 20;

const ANTHROPIC: &str = r#"data: {"type":"message_start","message":{"usage":{"input_tokens":7,"output_tokens":1}}}
data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}
data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hello"}}
data: {"type":"content_block_stop","index":0}
data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":5}}
data: {"type":"message_stop"}
"#;

const CHAT: &str = r#"data: {"choices":[{"delta":{"content":"hello"}}]}
data: {"choices":[{"delta":{},"finish_reason":"stop"}]}
data: [DONE]
"#;

fn read_request(stream: &TcpStream) {
    let mut reader = BufReader::new(stream);
    let mut length = 0;
    for line in reader.by_ref().lines().map_while(Result::ok) {
        if line.is_empty() {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    reader.read_exact(&mut vec![0; length]).unwrap();
}

/// 回 `status`，本文是 `body`，沒有 `content-length`。回傳網址與請求次數。
fn stub(status: u16, body: String) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            counter.fetch_add(1, Ordering::SeqCst);
            read_request(&stream);
            let kind = if status == 200 { "text/event-stream" } else { "application/json" };
            let head = format!("HTTP/1.1 {status} X\r\ncontent-type: {kind}\r\nconnection: close\r\n\r\n");
            // 用戶端超過上限就斷線，寫入失敗是預期的。
            let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body.as_bytes()));
        }
    });
    (address, requests)
}

async fn anthropic(address: String) -> anyhow::Result<Generation> {
    AnthropicModel::with_timeouts(address, Some("test-key".into()), "test-model".into(), ClientTimeouts::default())
        .with_default_max_tokens(32_000)
        .generate("hi", None)
        .await
}

async fn chat(address: String) -> anyhow::Result<Generation> {
    let config = ChatConfig {
        provider_id: "acme".into(),
        base_url: address,
        model: "m1".into(),
        version: "0.0.0-test".into(),
        headers: ExtraHeaders::new(),
        max_tokens_field: MaxTokensField::default(),
        limit_output: None,
        limit_context: None,
        effort: None,
        effort_levels: Vec::new(),
        key_source: None,
        protocol: Protocol::default(),
        reasoning_summary: false,
    };
    ChatCompletionsModel::new(config, None).generate("hi", None).await
}

fn endless_line() -> String {
    format!("data: {}", MARK.repeat(NINE_MIB / MARK.len()))
}

/// 同樣超過單行上限的資料量，但分成許多行。
fn long_stream(events: &str) -> String {
    let comment = format!(": {}\n", MARK.repeat(100));
    format!("{}{events}", comment.repeat(NINE_MIB / comment.len()))
}

#[tokio::test]
async fn d438_a_line_without_end_fails_once() {
    for is_chat in [false, true] {
        let (address, requests) = stub(200, endless_line());
        let result = if is_chat { chat(address).await } else { anthropic(address).await };
        let error = result.unwrap_err().to_string();
        assert!(error.contains("SSE 單行 8388608 位元組"), "chat={is_chat}: {error}");
        assert!(!error.contains("D438-MARK"), "chat={is_chat}: {error}");
        assert_eq!(requests.load(Ordering::SeqCst), 1, "chat={is_chat}");
    }
}

#[tokio::test]
async fn d438_the_same_amount_in_lines_succeeds() {
    let (address, _) = stub(200, long_stream(ANTHROPIC));
    assert_eq!(anthropic(address).await.unwrap().text, "hello");
    let (address, _) = stub(200, long_stream(CHAT));
    assert_eq!(chat(address).await.unwrap().text, "hello");
}

#[tokio::test]
async fn d438_a_huge_error_body_keeps_the_status() {
    for is_chat in [false, true] {
        let (address, requests) = stub(400, MARK.repeat((2 << 20) / MARK.len()));
        let error = if is_chat { chat(address).await } else { anthropic(address).await }.unwrap_err();
        assert_eq!(http_status_of(&error), Some(400), "chat={is_chat}: {error}");
        assert!(error.to_string().len() < 1000, "chat={is_chat}: {}", error.to_string().len());
        assert_eq!(requests.load(Ordering::SeqCst), 1, "chat={is_chat}");
    }
}
