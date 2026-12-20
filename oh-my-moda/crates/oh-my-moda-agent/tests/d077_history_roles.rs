//! D-077：注入歷史時保留 user／assistant 角色（anthropic 與 moda 兩條路徑）。
//!
//! 以真的 `AnthropicModel`／`ModaModel` 打 127.0.0.1 stub，記錄送出的請求 body，
//! 驗證 messages 的角色序列與 tool_use／tool_result 配對。歷史注入方式與
//! `Agent::run` 相同：recorder snapshot → `to_generation` → `loop_.history`。

use oh_my_moda_agent::AgenticLoop;
use oh_my_moda_agent::history::{HistoryEntry, HistoryRecorder, HistoryToolCall};
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::Model;
use oh_my_moda_model::{AnthropicModel, ModaModel};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const ANTHROPIC_REPLY: &str = r#"{"id":"m","type":"message","role":"assistant","model":"x","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
const MODA_REPLY: &str = r#"{"choices":[{"message":{"role":"assistant","content":"ok"}}]}"#;

#[derive(Clone, Copy)]
enum Path {
    Anthropic,
    Moda,
}

/// 依序接受 `n` 個連線，每個都回 `reply`，回傳各請求的 body（JSON）。
async fn serve(reply: &'static str, n: usize) -> (String, tokio::task::JoinHandle<Vec<Value>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let mut bodies = Vec::new();
        for _ in 0..n {
            let (mut sock, _) = listener.accept().await.unwrap();
            bodies.push(read_body(&mut sock).await);
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                reply.len(),
                reply
            );
            sock.write_all(resp.as_bytes()).await.unwrap();
        }
        bodies
    });
    (base, handle)
}

async fn read_body(sock: &mut tokio::net::TcpStream) -> Value {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        let n = sock.read(&mut tmp).await.unwrap();
        assert!(n > 0, "client closed before full request");
        buf.extend_from_slice(&tmp[..n]);
        let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .map(|v| v.trim().parse::<usize>().unwrap())
            .unwrap_or(0);
        if buf.len() >= end + 4 + len {
            return serde_json::from_slice(&buf[end + 4..end + 4 + len]).unwrap();
        }
    }
}

fn model(path: Path, base: String) -> Arc<dyn Model> {
    match path {
        Path::Anthropic => Arc::new(AnthropicModel::new(base, Some("test-key".into()), "m".into())),
        Path::Moda => Arc::new(ModaModel::new(base, Some("test-key".into())).with_default_model(Some("m".into()))),
    }
}

/// 與 `Agent::run` 相同的注入：recorder snapshot → Generation → loop 歷史。
async fn run_turn(model: Arc<dyn Model>, rec: &HistoryRecorder, prompt: &str) -> String {
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    let mut loop_ = AgenticLoop::new(model, tools, Arc::new(Settings::default()));
    loop_.render_tool_events = false;
    loop_.history = rec.snapshot().iter().map(HistoryEntry::to_generation).collect();
    loop_.history_recorder = Some(rec.clone());
    loop_.run(prompt.to_string(), None).await.expect("run")
}

/// 跑 `prompts.len()` 個回合，回傳最後一個請求的 messages。
async fn last_request_messages(path: Path, initial: Vec<HistoryEntry>, prompts: &[&str]) -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    let rec = HistoryRecorder::open(dir.path().join("s.messages.jsonl"), initial);
    let reply = match path {
        Path::Anthropic => ANTHROPIC_REPLY,
        Path::Moda => MODA_REPLY,
    };
    let (base, handle) = serve(reply, prompts.len()).await;
    for p in prompts {
        assert_eq!(run_turn(model(path, base.clone()), &rec, p).await, "ok");
    }
    let bodies = handle.await.unwrap();
    let body = bodies.last().unwrap();
    assert!(!body.to_string().contains("\\u0000"), "sentinel leaked into request: {body}");
    body["messages"].as_array().unwrap().clone()
}

fn roles(messages: &[Value]) -> Vec<&str> {
    messages.iter().map(|m| m["role"].as_str().unwrap()).collect()
}

/// assistant 訊息的文字（anthropic：content blocks；moda：content 字串）。
fn text_of(m: &Value) -> String {
    match &m["content"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("|"),
        other => panic!("unexpected content: {other}"),
    }
}

fn user(text: &str) -> HistoryEntry {
    HistoryEntry::User { text: text.into() }
}

fn assistant(text: &str) -> HistoryEntry {
    HistoryEntry::Assistant { text: text.into(), tool_calls: Vec::new() }
}

async fn assert_resume_roles(path: Path) {
    let msgs = last_request_messages(path, vec![user("q1"), assistant("a1")], &["q2"]).await;
    assert_eq!(roles(&msgs), ["user", "assistant", "user"], "{msgs:?}");
    assert_eq!(text_of(&msgs[0]), "q1");
    assert_eq!(text_of(&msgs[1]), "a1");
    assert_eq!(text_of(&msgs[2]), "q2");
}

#[tokio::test]
async fn ac1a_resume_plain_text_anthropic() {
    assert_resume_roles(Path::Anthropic).await;
}

#[tokio::test]
async fn ac1a_resume_plain_text_moda() {
    assert_resume_roles(Path::Moda).await;
}

async fn assert_second_turn_roles(path: Path) {
    let msgs = last_request_messages(path, Vec::new(), &["q1", "q2"]).await;
    assert_eq!(roles(&msgs), ["user", "assistant", "user"], "{msgs:?}");
    assert_eq!(text_of(&msgs[1]), "ok");
    assert_eq!(text_of(&msgs[2]), "q2");
}

#[tokio::test]
async fn ac1b_interactive_second_turn_anthropic() {
    assert_second_turn_roles(Path::Anthropic).await;
}

#[tokio::test]
async fn ac1b_interactive_second_turn_moda() {
    assert_second_turn_roles(Path::Moda).await;
}

fn tool_history() -> Vec<HistoryEntry> {
    vec![
        user("q1"),
        HistoryEntry::Assistant {
            text: String::new(),
            tool_calls: vec![HistoryToolCall { id: "c1".into(), name: "Bash".into(), arguments: json!({"command": "ls"}) }],
        },
        HistoryEntry::ToolResult { tool_call_id: "c1".into(), content: "out".into() },
        assistant("a1"),
    ]
}

#[tokio::test]
async fn ac2_tool_history_anthropic() {
    let msgs = last_request_messages(Path::Anthropic, tool_history(), &["q2"]).await;
    assert_eq!(roles(&msgs), ["user", "assistant", "user", "assistant", "user"], "{msgs:?}");
    assert_eq!(msgs[1]["content"][0]["type"], "tool_use");
    assert_eq!(msgs[1]["content"][0]["id"], "c1");
    assert_eq!(msgs[2]["content"][0]["type"], "tool_result");
    assert_eq!(msgs[2]["content"][0]["tool_use_id"], "c1");
    assert_eq!(msgs[2]["content"].as_array().unwrap().len(), 1, "tool_result message must not absorb text");
    assert_eq!(text_of(&msgs[3]), "a1");
    assert_eq!(msgs[4]["content"].as_array().unwrap().len(), 1, "a1 must not be merged into the new user turn");
    assert_eq!(text_of(&msgs[4]), "q2");
}

#[tokio::test]
async fn ac2_tool_history_moda() {
    let msgs = last_request_messages(Path::Moda, tool_history(), &["q2"]).await;
    assert_eq!(roles(&msgs), ["user", "assistant", "tool", "assistant", "user"], "{msgs:?}");
    assert_eq!(msgs[1]["tool_calls"][0]["id"], "c1");
    assert_eq!(msgs[2]["tool_call_id"], "c1");
    assert_eq!(text_of(&msgs[2]), "out");
    assert_eq!(text_of(&msgs[3]), "a1");
    assert_eq!(text_of(&msgs[4]), "q2");
}
