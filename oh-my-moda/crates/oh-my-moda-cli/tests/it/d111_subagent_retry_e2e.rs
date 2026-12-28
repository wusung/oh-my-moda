//! D-111（REQ-012 FR-012-11，AC-012-16）：stream-json 的子代理重試 `tool_progress` 端對端測試。
//!
//! 假端點先讓子代理模型請求失敗（529），再重試成功；驗證 `subagent_retry` 與恢復事件欄位正確。
#![cfg(unix)]

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 模擬 Anthropic 回傳一個 Agent tool_use（產生子代理）。純 JSON。
fn agent_tool_use_response(tool_use_id: &str, prompt: &str) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{
            "type": "tool_use",
            "id": tool_use_id,
            "name": "Agent",
            "input": {"description": "sub probe", "prompt": prompt, "subagent_type": "general-purpose"}
        }],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 11, "output_tokens": 1}
    })
    .to_string()
}

/// 模擬 Anthropic 回傳純文字（子代理的最終輸出）。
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

/// 執行 ommd。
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
        .arg("delegate to subagent")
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

/// AC-012-16：子代理重試時送 `tool_progress`（含 `subagent_retry`），恢復後送不含
/// `subagent_retry` 的 `tool_progress`；`error_status`、`error_category`、`attempt` 欄位正確。
#[test]
fn ac16_subagent_retry_event() {
    crate::isolated::isolated!();
    let agent_tool_use_id = "toolu_agent_1";
    let script = vec![
        // 主對話：回 Agent tool_use，產生子代理
        Act::Json(agent_tool_use_response(agent_tool_use_id, "say SUBAGENT-RETRY-TEXT")),
        // 子代理模型請求：529 過載，觸發重試（attempt 1）
        Act::Status(529),
        // 子代理重試：再次 529，觸發第二次重試（attempt 2）
        Act::Status(529),
        // 子代理重試：成功，回純文字
        Act::Json(text_response("SUBAGENT-RETRY-TEXT")),
        // 主對話收到 tool_result 後回最終回答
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

    // 找出 subagent_retry 事件（應有兩則，attempt 分別為 1、2）
    let retries: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "tool_progress" && e.get("subagent_retry").is_some())
        .collect();
    assert_eq!(retries.len(), 2, "應該恰有兩則 subagent_retry：{stdout}");

    // 無 system/api_retry（主對話不重試，子代理重試送 tool_progress 而非 system）
    let api_retries: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "system" && e["subtype"] == "api_retry")
        .collect();
    assert!(api_retries.is_empty(), "不應有 system/api_retry：{stdout}");

    // 依序檢查 attempt 為 1、2
    let mut attempts: Vec<u64> = Vec::new();
    for retry in &retries {
        assert_eq!(retry["tool_name"], "Agent", "{retry}");
        assert_eq!(
            retry["parent_tool_use_id"], agent_tool_use_id, "{retry}"
        );
        assert!(
            !retry.as_object().unwrap().contains_key("heartbeat"),
            "不應含 heartbeat：{retry}"
        );
        assert_eq!(
            retry["session_id"], init_session_id,
            "session_id 應等於 system/init：{retry}"
        );
        assert!(retry["elapsed_time_seconds"].is_u64(), "{retry}");
        let sr = retry["subagent_retry"].clone();
        assert_eq!(sr["error_status"], 529, "{sr}");
        assert_eq!(sr["error_category"], "overloaded", "{sr}");
        assert!(sr["attempt"].is_u64(), "{sr}");
        attempts.push(sr["attempt"].as_u64().unwrap());
        assert!(sr["agent_id"].is_string(), "{sr}");
        assert!(sr["max_retries"].is_u64(), "{sr}");
        assert!(sr["retry_delay_ms"].is_u64(), "{sr}");
        assert!(
            !retry.to_string().contains("SUBAGENT-RETRY-TEXT"),
            "重試事件不應含 prompt：{retry}"
        );
    }
    assert_eq!(attempts, vec![1, 2], "attempt 應依序為 1、2：{attempts:?}");

    // 應該有恢復事件（不含 subagent_retry，不含 heartbeat）
    let recovered: Vec<&Value> = evs
        .iter()
        .filter(|e| {
            e["type"] == "tool_progress"
                && e.get("subagent_retry").is_none()
                && !e.as_object().unwrap().contains_key("heartbeat")
        })
        .collect();
    assert!(!recovered.is_empty(), "應該有恢復事件：{stdout}");

    for rec in &recovered {
        assert_eq!(rec["tool_name"], "Agent", "{rec}");
        assert_eq!(
            rec["parent_tool_use_id"], agent_tool_use_id, "{rec}"
        );
        assert!(
            !rec.as_object().unwrap().contains_key("heartbeat"),
            "{rec}"
        );
        assert_eq!(
            rec["session_id"], init_session_id,
            "恢復事件 session_id 應等於 system/init：{rec}"
        );
        assert!(rec["elapsed_time_seconds"].is_u64(), "{rec}");
        assert!(
            rec.get("subagent_retry").is_none(),
            "恢復事件不應含 subagent_retry：{rec}"
        );
    }

    // 最終 result 應該成功
    let result = evs.iter().find(|e| e["type"] == "result").unwrap();
    assert_eq!(result["is_error"], false, "{result}");
}

/// AC-012-16（無重試）：子代理第一次即成功，不應送 `subagent_retry`，也不應送恢復事件。
#[test]
fn ac16_subagent_no_retry_no_recovery() {
    crate::isolated::isolated!();
    let agent_tool_use_id = "toolu_agent_1";
    let script = vec![
        // 主對話：回 Agent tool_use，產生子代理
        Act::Json(agent_tool_use_response(agent_tool_use_id, "say SUBAGENT-NO-RETRY")),
        // 子代理模型請求：立即成功，不觸發重試
        Act::Json(text_response("SUBAGENT-NO-RETRY")),
        // 主對話收到 tool_result 後回最終回答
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
    assert!(types.contains(&"result"), "{types:?}");

    // 不應有 subagent_retry 事件
    let retries: Vec<&Value> = evs
        .iter()
        .filter(|e| e["type"] == "tool_progress" && e.get("subagent_retry").is_some())
        .collect();
    assert!(retries.is_empty(), "不應有 subagent_retry 事件：{stdout}");

    // 不應有恢復事件（未重試，不送）
    let recovered: Vec<&Value> = evs
        .iter()
        .filter(|e| {
            e["type"] == "tool_progress"
                && e.get("subagent_retry").is_none()
                && !e.as_object().unwrap().contains_key("heartbeat")
        })
        .collect();
    assert!(recovered.is_empty(), "未重試時不應有恢復事件：{stdout}");

    // 最終 result 應該成功
    let result = evs.iter().find(|e| e["type"] == "result").unwrap();
    assert_eq!(result["is_error"], false, "{result}");
}
