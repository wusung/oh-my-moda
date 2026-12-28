//! D-111（REQ-012 FR-012-11，AC-012-17）：stream-json 的平行子代理端對端測試。
//!
//! 假端點一次回傳兩個 Agent tool_use，產生兩個平行子代理；每個子代理先
//! 回 529（觸發重試），再成功。驗證兩則 `subagent_retry` 的 `parent_tool_use_id`
//! 與 `agent_id` 皆不同，而 `tool_use_id` 相同（同一助手訊息平行子代理共用）。
//! 驗證恢復事件在重試成功後送出，且無 `system/api_retry`。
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

/// HTTP 錯誤回應（給子代理模型請求，觸發重試）。
fn error_response(status: u16) -> String {
    serde_json::json!({"error": {"type": "overloaded_error", "message": "overloaded"}})
    .to_string()
}

#[derive(Clone)]
enum Act {
    Json(String),
    Status(u16),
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
                    respond(&mut stream, 200, "application/json", &body);
                }
                Act::Status(status) => {
                    let body = error_response(status);
                    respond(&mut stream, status, "application/json", &body);
                }
                Act::End => {
                    let body = r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#;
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

/// AC-012-17：兩個平行子代理各先回 529，重試後成功。斷言兩則 `subagent_retry`
/// 的 `parent_tool_use_id` 與 `agent_id` 皆不同，而 `tool_use_id` 相同；恢復事件
/// 在重試成功後送出；無 `system/api_retry`；無 `heartbeat` 欄位。
#[test]
fn ac17_parallel_subagents_retry_and_recover() {
    crate::isolated::isolated!();
    let id1 = "toolu_agent_1";
    let id2 = "toolu_agent_2";
    let script = vec![
        // 主對話：回兩個 Agent tool_use
        Act::Json(dual_agent_tool_use_response(id1, id2)),
        // 子代理 1：529，然後成功
        Act::Status(529),
        Act::Json(text_response("SUB-PARALLEL-ONE")),
        // 子代理 2：529，然後成功
        Act::Status(529),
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
    assert!(
        evs.iter().any(|e| e["subtype"] == "init"),
        "system/init event: {types:?}"
    );
    assert!(types.contains(&"tool_progress"), "{types:?}");
    assert!(types.contains(&"result"), "{types:?}");

    // system/init 的 session_id
    let init_session_id = evs
        .iter()
        .find(|e| e["subtype"] == "init")
        .and_then(|e| e["session_id"].as_str())
        .unwrap();

    // 找出 subagent_retry 事件（應有兩則，各子代理一則）
    let retries: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "tool_progress" && e.get("subagent_retry").is_some())
        .collect();
    assert_eq!(retries.len(), 2, "應該恰有兩則 subagent_retry：{stdout}");

    // 無 system/api_retry（主對話不重試）
    let api_retries: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "system" && e["subtype"] == "api_retry")
        .collect();
    assert!(api_retries.is_empty(), "不應有 system/api_retry：{stdout}");

    // 收集 parent_tool_use_id、agent_id、tool_use_id、session_id
    let mut parent_ids: Vec<&str> = Vec::new();
    let mut agent_ids: Vec<&str> = Vec::new();
    let mut tool_use_ids: Vec<&str> = Vec::new();
    let mut retry_session_ids: Vec<&str> = Vec::new();
    for retry in &retries {
        assert_eq!(retry["tool_name"], "Agent", "{retry}");
        assert!(
            !retry.as_object().unwrap().contains_key("heartbeat"),
            "不應含 heartbeat：{retry}"
        );
        parent_ids.push(retry["parent_tool_use_id"].as_str().unwrap());
        agent_ids.push(retry["subagent_retry"]["agent_id"].as_str().unwrap());
        tool_use_ids.push(retry["tool_use_id"].as_str().unwrap());
        retry_session_ids.push(retry["session_id"].as_str().unwrap());

        let sr = retry["subagent_retry"].clone();
        assert_eq!(sr["error_status"], 529, "{sr}");
        assert_eq!(sr["error_category"], "overloaded", "{sr}");
        assert!(sr["attempt"].is_u64(), "{sr}");
        assert!(sr["max_retries"].is_u64(), "{sr}");
        assert!(sr["retry_delay_ms"].is_u64(), "{sr}");
    }

    // 兩個子代理的 parent_tool_use_id 應分別是 id1、id2（不同）
    assert!(
        parent_ids.contains(&id1),
        "應該有 parent_tool_use_id={id1}：{parent_ids:?}"
    );
    assert!(
        parent_ids.contains(&id2),
        "應該有 parent_tool_use_id={id2}：{parent_ids:?}"
    );
    assert_ne!(parent_ids[0], parent_ids[1], "兩個 parent_tool_use_id 應不同");

    // agent_id 亦應不同
    assert_ne!(agent_ids[0], agent_ids[1], "兩個 agent_id 應不同");

    // tool_use_id 應相同（同一助手訊息平行子代理共用）
    assert_eq!(tool_use_ids[0], tool_use_ids[1], "平行子代理 tool_use_id 應相同");
    assert!(
        tool_use_ids[0].starts_with("agent_"),
        "tool_use_id 應為 agent_<助手訊息 id>：{}",
        tool_use_ids[0]
    );

    // session_id 應等於 system/init 的值
    for sid in &retry_session_ids {
        assert_eq!(*sid, init_session_id, "session_id 應等於 system/init：{sid}");
    }

    // 應有兩則恢復事件（不含 subagent_retry，不含 heartbeat）
    let recovered: Vec<&Value> = evs
        .iter()
        .filter(|e| {
            e["type"] == "tool_progress"
                && e.get("subagent_retry").is_none()
                && !e.as_object().unwrap().contains_key("heartbeat")
        })
        .collect();
    assert_eq!(
        recovered.len(),
        2,
        "應該恰有兩則恢復事件：{stdout}"
    );

    for rec in &recovered {
        assert_eq!(rec["tool_name"], "Agent", "{rec}");
        assert!(
            !rec.as_object().unwrap().contains_key("heartbeat"),
            "{rec}"
        );
        assert!(
            rec.get("subagent_retry").is_none(),
            "恢復事件不應含 subagent_retry：{rec}"
        );
    }

    // 最終 result 應該成功
    let result = evs.iter().find(|e| e["type"] == "result").unwrap();
    assert_eq!(result["is_error"], false, "{result}");
}