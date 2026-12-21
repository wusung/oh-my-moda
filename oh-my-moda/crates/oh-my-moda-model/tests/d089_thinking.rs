//! D-089：模型層解析 thinking block（anthropic 串流／JSON 本體、moda reasoning 欄位）。

use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ModaModel, ThinkingBlock};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// 對每個連線回同一份本體；GET（模型清單）回 404。
async fn serve(ctype: &'static str, body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut buf, mut tmp) = (Vec::new(), [0u8; 4096]);
            loop {
                let n = sock.read(&mut tmp).await.unwrap();
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).to_ascii_lowercase();
                let Some((head, rest)) = text.split_once("\r\n\r\n") else {
                    assert!(n > 0, "client closed early");
                    continue;
                };
                let len = head.lines().find_map(|l| l.strip_prefix("content-length:"));
                if n == 0 || rest.len() >= len.map_or(0, |v| v.trim().parse().unwrap()) {
                    break;
                }
            }
            let (status, body) = if buf.starts_with(b"GET ") { (404, "{}") } else { (200, body.as_str()) };
            let reply = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            sock.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    format!("http://{addr}")
}

async fn anthropic(ctype: &'static str, body: String) -> Generation {
    let url = serve(ctype, body).await;
    AnthropicModel::new(url, Some("test-key".into()), "test-model".into())
        .with_default_max_tokens(32_000)
        .generate("hi", None)
        .await
        .unwrap()
}

fn expected() -> Vec<ThinkingBlock> {
    vec![
        ThinkingBlock::Thinking { thinking: "step one".into(), signature: "sig-ab".into() },
        ThinkingBlock::Redacted { data: "ENC".into() },
    ]
}

#[tokio::test]
async fn sse_thinking_signature_and_redacted_are_kept() {
    let delta = |i: u32, d: Value| json!({"type": "content_block_delta", "index": i, "delta": d});
    let start = |i: u32, b: Value| json!({"type": "content_block_start", "index": i, "content_block": b});
    let body: String = [
        json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}}),
        start(0, json!({"type": "thinking", "thinking": "", "signature": ""})),
        delta(0, json!({"type": "thinking_delta", "thinking": "step "})),
        delta(0, json!({"type": "thinking_delta", "thinking": "one"})),
        delta(0, json!({"type": "signature_delta", "signature": "sig-"})),
        delta(0, json!({"type": "signature_delta", "signature": "ab"})),
        json!({"type": "content_block_stop", "index": 0}),
        start(1, json!({"type": "redacted_thinking", "data": "ENC"})),
        start(2, json!({"type": "text", "text": ""})),
        delta(2, json!({"type": "text_delta", "text": "answer"})),
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}}),
        json!({"type": "message_stop"}),
    ]
    .iter()
    .map(|e| format!("data: {e}\n\n"))
    .collect();
    let g = anthropic("text/event-stream", body).await;
    assert_eq!(g.thinking, expected());
    assert_eq!(g.text, "answer", "thinking 不得混入 text");
}

#[tokio::test]
async fn json_body_thinking_is_kept() {
    let body = json!({"type": "message", "stop_reason": "end_turn", "content": [
        {"type": "thinking", "thinking": "step one", "signature": "sig-ab"},
        {"type": "redacted_thinking", "data": "ENC"},
        {"type": "text", "text": "answer"}
    ]});
    let g = anthropic("application/json", body.to_string()).await;
    assert_eq!(g.thinking, expected());
    assert_eq!(g.text, "answer");
}

#[tokio::test]
async fn moda_reasoning_content_becomes_unsigned_thinking() {
    let body = json!({"choices": [{"message": {"content": "answer", "reasoning_content": "because"}}]});
    let url = serve("application/json", body.to_string()).await;
    let model = ModaModel::new(url, Some("test-key".into())).with_default_model(Some("m".into()));
    let g = model.generate("hi", None).await.unwrap();
    assert_eq!(g.text, "answer");
    assert_eq!(g.thinking, vec![ThinkingBlock::Thinking { thinking: "because".into(), signature: String::new() }]);
}
