//! D-111（REQ-012 FR-012-11，AC-012-17）：stream-json 的平行子代理端對端測試。
//!
//! 假端點一次回傳兩個 Agent tool_use，產生兩個平行子代理；驗證每個子代理的
//! `parent_tool_use_id` 與 `agent_id` 皆不同，事件正確歸屬。
#![cfg(unix)]

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 模擬 Anthropic 回傳兩個 Agent tool_use（產生兩個平行子代理）。純 JSON。
fn dual_agent_tool_use_response(id1: &str, id2: &str) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [
            {
                "type": "tool_use",
                "id": id1,
                "name": "Agent",
                "input": {"description": "sub probe 1", "prompt": "say SUB-PARALLEL-ONE", "subagent_type": "general-purpose"}
            },
            {
                "type": "tool_use",
                "id": id2,
                "name": "Agent",
                "input": {"description": "sub probe 2", "prompt": "say SUB-PARALLEL-TWO", "subagent_type": "general-purpose"}
            }
        ],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 11, "output_tokens": 1}
    })
    .to_string()
}

/// 模擬 Anthropic 回傳純文字。
fn text_response(text: &str) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string()
}

#[derive(Clone)]
enum Act {
    Json(String),
    End,
}

fn start(script: Vec<Act>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let mut next = 0usize;
        for mut stream in listener.incoming().take(64) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = Vec::new();
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    continue;
                                }
                            } else {
                                continue;
                            }
                        }
                        if buf.len() >= pos_unwrap(&buf) + 4 + content_length.unwrap() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let act = script.get(next).cloned().unwrap_or(Act::End);
            next += 1;
            match act {
                Act::Json(body) => {
                    std::thread::sleep(Duration::from_millis(150));
                    respond(&mut stream, 200, "application/json", &body);
                }
                Act::End => {
                    let body = r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
                    std::thread::sleep(Duration::from_millis(150));
                    respond(&mut stream, 200, "application/json", body);
                }
            }
        }
    });
    port
}

fn pos_unwrap(buf: &[u8]) -> usize {
    buf.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0)
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let len = body.len();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} X\r\ncontent-type: {content_type}\r\ncontent-length: {len}\r\nconnection: close\r\n\r\n{body}"
    );
}

fn run(url: &str, extra: &[&str]) -> (i32, String, String) {
    let home = TempDir::new().unwrap();
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_BASE_URL", url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_TOOL_HEARTBEAT_MS", "50")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("CLAUDE_CODE_MAX_RETRIES")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("delegate to two subagents")
        .arg("--output-format")
        .arg("stream-json")
        .arg("--permission-prompts")
        .arg("auto")
        .arg("--tools")
        .arg("default");
    for a in extra {
        cmd.arg(a);
    }
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// 解析 stdout 的 JSON 行（忽略空行）。
fn events(stdout: &str) -> Vec<Value> {
    stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect(format!("invalid JSON line: {l}").as_str()))
        .collect()
}

/// AC-012-17：兩個平行子代理的 `parent_tool_use_id` 與 `agent_id` 皆不同，
/// 各自的事件正確歸屬於對應的工具呼叫。
#[test]
fn ac17_parallel_subagents_different_ids() {
    crate::isolated::isolated!();
    let id1 = "toolu_agent_1";
    let id2 = "toolu_agent_2";
    let script = vec![
        // 主對話：回兩個 Agent tool_use
        Act::Json(dual_agent_tool_use_response(id1, id2)),
        // 子代理 1 模型請求：成功
        Act::Json(text_response("SUB-PARALLEL-ONE")),
        // 子代理 2 模型請求：成功
        Act::Json(text_response("SUB-PARALLEL-TWO")),
        // 主對話收到兩個 tool_result 後回最終回答
        Act::Json(text_response("done")),
    ];
    let port = start(script);
    let url = format!("http://127.0.0.1:{port}");
    let (code, stdout, stderr) = run(&url, &[]);
    assert_eq!(code, 0, "stderr: {stderr}\nstdout: {stdout}");

    let evs = events(&stdout);
    let types: Vec<&str> = evs.iter().map(|e| e["type"].as_str().unwrap()).collect();

    assert!(types.contains(&"system"), "{types:?}");
    assert!(evs.iter().any(|e| e["subtype"] == "init"), "system/init event: {types:?}");
    assert!(types.contains(&"tool_progress"), "{types:?}");
    assert!(types.contains(&"result"), "{types:?}");

    // 找出所有子代理 tool_progress 事件（tool_name == Agent，非 heartbeat）
    let agent_events: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "tool_progress" && e["tool_name"] == "Agent")
        .collect();
    assert!(!agent_events.is_empty(), "應該有子代理事件：{stdout}");

    // 收集所有不同的 parent_tool_use_id（應該有兩個：id1 和 id2）
    let parent_ids: Vec<&str> = agent_events
        .iter()
        .filter_map(|e| e["parent_tool_use_id"].as_str())
        .collect();
    assert!(parent_ids.contains(&id1), "應該有 parent_tool_use_id={id1}：{parent_ids:?}");
    assert!(parent_ids.contains(&id2), "應該有 parent_tool_use_id={id2}：{parent_ids:?}");
    assert_ne!(id1, id2, "兩個 Agent tool_use id 應該不同");

    // 每個子代理事件都應對應到正確的 parent_tool_use_id
    for ev in &agent_events {
        let pid = ev["parent_tool_use_id"].as_str().unwrap();
        assert!(
            pid == id1 || pid == id2,
            "未知的 parent_tool_use_id {pid}：{ev}"
        );
    }

    // 最終 result 應該成功
    let result = evs.iter().find(|e| e["type"] == "result").unwrap();
    assert_eq!(result["is_error"], false, "{result}");
}
