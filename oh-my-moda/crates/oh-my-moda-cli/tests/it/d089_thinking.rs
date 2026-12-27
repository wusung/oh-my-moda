//! D-089：thinking block 端到端（mock Messages API）：stream-json 輸出、續回合回送、
//! 子代理轉發、`--continue` 續接、請求參數開關。

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

/// 依序回覆 `replies`（每筆為 content blocks）；GET（模型清單）回 404 不佔回覆。回傳 port 與請求本體。
fn start_mock(replies: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = BufReader::new(stream.unwrap());
            let (mut first, mut len) = (String::new(), 0usize);
            reader.read_line(&mut first).unwrap();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    len = v.trim().parse().unwrap();
                }
            }
            let mut body = vec![0u8; len];
            reader.read_exact(&mut body).unwrap();
            let (status, ctype, reply) = if first.starts_with("GET ") {
                (404, "application/json", "{}".to_string())
            } else {
                let mut seen = seen.lock().unwrap();
                let content = replies.get(seen.len()).cloned().unwrap_or_else(|| json!([text("exhausted")]));
                seen.push(serde_json::from_slice(&body).unwrap());
                (200, "text/event-stream", sse(content.as_array().unwrap()))
            };
            let _ = write!(
                reader.get_mut(),
                "HTTP/1.1 {status} X\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            );
        }
    });
    (port, requests)
}

/// 把 content blocks 轉成 SSE 事件（thinking／signature／text／tool input 以 delta 傳送）。
fn sse(content: &[Value]) -> String {
    let mut events = vec![json!({"type": "message_start", "message": {"usage": {"input_tokens": 1, "output_tokens": 1}}})];
    let mut stop = "end_turn";
    for (i, block) in content.iter().enumerate() {
        let mut start = block.clone();
        let deltas = match block["type"].as_str().unwrap() {
            "thinking" => {
                start = json!({"type": "thinking", "thinking": "", "signature": ""});
                vec![
                    json!({"type": "thinking_delta", "thinking": block["thinking"]}),
                    json!({"type": "signature_delta", "signature": block["signature"]}),
                ]
            }
            "text" => {
                start["text"] = json!("");
                vec![json!({"type": "text_delta", "text": block["text"]})]
            }
            "tool_use" => {
                stop = "tool_use";
                start["input"] = json!({});
                vec![json!({"type": "input_json_delta", "partial_json": block["input"].to_string()})]
            }
            _ => vec![],
        };
        events.push(json!({"type": "content_block_start", "index": i, "content_block": start}));
        events.extend(deltas.into_iter().map(|d| json!({"type": "content_block_delta", "index": i, "delta": d})));
        events.push(json!({"type": "content_block_stop", "index": i}));
    }
    events.push(json!({"type": "message_delta", "delta": {"stop_reason": stop}, "usage": {"output_tokens": 2}}));
    events.push(json!({"type": "message_stop"}));
    events.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap())).collect()
}

fn text(t: &str) -> Value {
    json!({"type": "text", "text": t})
}

fn thinking(t: &str) -> Value {
    json!({"type": "thinking", "thinking": t, "signature": format!("sig-{t}")})
}

fn redacted() -> Value {
    json!({"type": "redacted_thinking", "data": "ENC"})
}

fn read_call() -> Value {
    json!({"type": "tool_use", "id": "toolu_1", "name": "read", "input": {"path": "Cargo.toml"}})
}

/// 執行 ommd，回傳 stdout 的 JSON 行。
fn run(home: &Path, port: u16, args: &[&str], envs: &[(&str, &str)]) -> Vec<Value> {
    let out = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(args)
        .args(["--output-format", "stream-json", "--permission-prompts", "auto"])
        .env("HOME", home)
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMMD_SESSIONS_DIR")
        .env_remove("OMMD_MAX_TOKENS")
        .env_remove("MAX_THINKING_TOKENS")
        .envs(envs.iter().copied())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "stdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&out.stderr));
    stdout.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn assistant_contents(lines: &[Value]) -> Vec<&Value> {
    lines.iter().filter(|l| l["type"] == "assistant").map(|l| &l["message"]["content"]).collect()
}

#[test]
fn stream_json_and_tool_continuation_keep_thinking() {
    let home = tempfile::tempdir().unwrap();
    let first = json!([thinking("plan"), redacted(), read_call()]);
    let (port, reqs) = start_mock(vec![first.clone(), json!([text("DONE")])]);
    let lines = run(home.path(), port, &["-p", "go"], &[]);
    assert_eq!(assistant_contents(&lines), vec![&first, &json!([text("DONE")])]);

    let reqs = reqs.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    assert!(reqs.iter().all(|r| r.get("thinking").is_none()), "未設 MAX_THINKING_TOKENS 不得送 thinking");
    let messages = reqs[1]["messages"].as_array().unwrap();
    let assistant = messages.iter().find(|m| m["role"] == "assistant").unwrap();
    assert_eq!(assistant["content"], first, "thinking 須原樣放在 tool_use 之前回送");
}

#[test]
fn max_thinking_tokens_enables_thinking_below_max_tokens() {
    let home = tempfile::tempdir().unwrap();
    let (port, reqs) = start_mock(vec![json!([thinking("plan"), read_call()]), json!([text("DONE")])]);
    let env = [("MAX_THINKING_TOKENS", "9000"), ("OMMD_MAX_TOKENS", "8000")];
    run(home.path(), port, &["-p", "go"], &env);
    let reqs = reqs.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    for r in reqs.iter() {
        assert_eq!(r["thinking"], json!({"type": "enabled", "budget_tokens": 7999}));
    }
}

#[test]
fn always_thinking_setting_enables_default_budget_and_env_zero_disables() {
    let home = tempfile::tempdir().unwrap();
    let settings = home.path().join("settings.json");
    std::fs::write(&settings, r#"{"alwaysThinkingEnabled":true}"#).unwrap();
    let file = ("OMMD_SETTINGS_FILE", settings.to_str().unwrap());
    let (port, reqs) = start_mock(vec![json!([text("A")]), json!([text("B")])]);
    run(home.path(), port, &["-p", "go"], &[file]);
    run(home.path(), port, &["-p", "go"], &[file, ("MAX_THINKING_TOKENS", "0")]);
    let reqs = reqs.lock().unwrap();
    assert_eq!(reqs[0]["thinking"]["budget_tokens"], 31_999);
    assert!(reqs[1].get("thinking").is_none());
}

#[test]
fn forward_subagent_text_includes_thinking() {
    let home = tempfile::tempdir().unwrap();
    let call = json!({"type": "tool_use", "id": "toolu_parent", "name": "Agent",
        "input": {"description": "d", "prompt": "p", "subagent_type": "general-purpose"}});
    let sub = json!([thinking("sub"), text("SUB")]);
    let (port, _) = start_mock(vec![json!([call]), sub.clone(), json!([text("MAIN")])]);
    let lines = run(home.path(), port, &["-p", "go", "--forward-subagent-text"], &[]);
    let forwarded = lines
        .iter()
        .find(|l| l["type"] == "assistant" && l["parent_tool_use_id"] == "toolu_parent")
        .unwrap_or_else(|| panic!("no forwarded message: {lines:#?}"));
    assert_eq!(forwarded["message"]["content"], sub);
}

#[test]
fn continued_session_replays_thinking() {
    let home = tempfile::tempdir().unwrap();
    let first = json!([thinking("plan"), text("ONE")]);
    let (port, reqs) = start_mock(vec![first.clone(), json!([text("TWO")])]);
    run(home.path(), port, &["-p", "go"], &[]);
    run(home.path(), port, &["--continue", "-p", "again"], &[]);
    let reqs = reqs.lock().unwrap();
    let messages = reqs[1]["messages"].as_array().unwrap();
    let assistant = messages.iter().find(|m| m["role"] == "assistant").expect("history replayed");
    assert_eq!(assistant["content"], first);
}
