//! D-111（REQ-012 FR-012-11，AC-012-14）：stream-json 的 `tool_progress` 心跳端對端測試。
//!
//! 用 `OMMD_TOOL_HEARTBEAT_MS` 縮短心跳間隔，驗證長時間工具執行期間送出心跳事件，
//! 以及 `parent_tool_use_id`、編號、事件順序等欄位正確。
#![cfg(unix)]

use serde_json::Value;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 模擬 Anthropic 回傳一個 tool_use（例如 bash 執行睡眠）。純 JSON（非 SSE）。
fn tool_use_response(tool_use_id: &str, tool_name: &str, input: Value) -> String {
    serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "tool_use", "id": tool_use_id, "name": tool_name, "input": input}],
        "stop_reason": "tool_use",
        "usage": {"input_tokens": 11, "output_tokens": 1}
    })
    .to_string()
}

/// 模擬 Anthropic 回傳純文字最終回答。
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

/// 啟動模擬端點，依序回覆 `script` 中的每一則 JSON 回應。
fn start(script: Vec<String>) -> u16 {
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
            // GET /v1/models 回 404，不佔腳本回覆
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            let body = script.get(next).cloned().unwrap_or_else(|| {
                r#"{"content":[{"type":"text","text":"pong"}],"stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}}"#.to_string()
            });
            next += 1;
            respond(&mut stream, 200, "application/json", &body);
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

/// 執行 ommd 並回傳 (exit_code, stdout, stderr)。設 `OMMD_TOOL_HEARTBEAT_MS=200`
/// 讓心跳間隔短到可在測試中觀察，不必等 30 秒。
fn run(url: &str, extra: &[&str]) -> (i32, String, String) {
    let home = TempDir::new().unwrap();
    let mut cmd = Command::new(BIN);
    cmd.env("HOME", home.path())
        .env("OMMD_BASE_URL", url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TOOL_HEARTBEAT_MS", "200")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("run a slow command")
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

/// AC-012-14：長時間工具執行期間送出編號心跳，`parent_tool_use_id` 指回工具呼叫，
/// 工具結束後不再送心跳，text 輸出不變，事件不含工具命令。
#[test]
fn ac14_heartbeat_during_slow_tool() {
    crate::isolated::isolated!();
    let tool_use_id = "toolu_slow_1";
    let script = vec![
        tool_use_response(tool_use_id, "bash", serde_json::json!({"command": "sleep 0.5"})),
        text_response("done"),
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

    let flag = TempDir::new().unwrap().path().join("tool_done");
    let script = vec![
        tool_use_response(tool_use_id, "bash", serde_json::json!({"command": format!("sh -c 'while [ ! -e {} ]; do sleep 0.02; done'", flag.display())})),
        text_response("done"),
    ];
    let port = start(script);
    let url = format!("http://127.0.0.1:{port}");

    let mut cmd = Command::new(BIN);
    cmd.env("HOME", TempDir::new().unwrap().path())
        .env("OMMD_BASE_URL", &url)
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_TOOL_HEARTBEAT_MS", "200")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .arg("-p")
        .arg("run a slow command")
        .arg("--output-format")
        .arg("stream-json")
        .arg("--permission-prompts")
        .arg("auto")
        .arg("--tools")
        .arg("default");

    let start = Instant::now();
    let mut child = cmd.spawn().expect("spawn ommd");
    let stdout = child.stdout.take().unwrap();
    let mut reader = std::io::BufReader::new(stdout);
    let mut line = String::new();
    let mut evs = Vec::new();
    let mut heartbeat_count = 0;
    let mut flag_created = false;
    let flag_path = flag.to_string_lossy().to_string();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let ev: Value = serde_json::from_str(trimmed).expect(format!("invalid JSON line: {trimmed}").as_str());
                evs.push(ev.clone());
                let is_hb = ev["type"] == "tool_progress"
                    && ev.get("heartbeat").and_then(|v| v.as_bool()) == Some(true);
                if is_hb {
                    heartbeat_count += 1;
                    if heartbeat_count == 2 && !flag_created {
                        std::fs::write(&flag, "").unwrap();
                        flag_created = true;
                    }
                }
            }
            Err(_) => break,
        }
    }

    let code = child.wait().expect("wait ommd").code().unwrap_or(-1);
    let elapsed = start.elapsed();
    assert_eq!(code, 0, "stderr:");

    let evs_str = evs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("
");
    let types: Vec<&str> = evs.iter().map(|e| e["type"].as_str().unwrap()).collect();

    assert!(types.contains(&"system"), "{types:?}");
    assert!(evs.iter().any(|e| e["subtype"] == "init"), "system/init event: {types:?}");
    assert!(types.contains(&"tool_progress"), "{types:?}");
    assert!(types.contains(&"result"), "{types:?}");

    // 找出所有心跳事件（heartbeat: true）
    let heartbeats: Vec<&Value> = evs
        .iter()
        .filter(|e| {
            e["type"] == "tool_progress"
                && e.get("heartbeat").and_then(|v| v.as_bool()) == Some(true)
        })
        .collect();
    assert!(heartbeats.len() >= 2, "應該至少有兩則心跳：{evs_str}");

    // 每個心跳的 parent_tool_use_id 都應該指回該次工具呼叫，不含工具參數
    for hb in &heartbeats {
        assert_eq!(hb["parent_tool_use_id"], tool_use_id, "{hb}");
        assert_eq!(hb["tool_name"], "bash", "{hb}");
        assert!(!hb.to_string().contains("sleep"), "心跳不應包含工具命令：{hb}");
        assert!(!hb.to_string().contains("tool_done"), "心跳不應包含旗標路徑：{hb}");
    }

    // 心跳編號應該連續從 0 開始
    for (i, hb) in heartbeats.iter().enumerate() {
        assert_eq!(
            hb["tool_use_id"],
            format!("{tool_use_id}-heartbeat-{i}"),
            "{hb}"
        );
    }

    // 最後一個 result 之後不應有 tool_progress 事件
    let result_idx = types.iter().position(|t| *t == "result").unwrap();
    let after_result = &evs[result_idx + 1..];
    assert!(
        !after_result.iter().any(|e| e["type"] == "tool_progress"),
        "result 之後不應有心跳：{evs_str}"
    );

    // 心跳則數 × 200ms 不得超過從啟動 ommd 到讀到 result 的實際時間
    let heartbeat_budget = heartbeats.len() as u128 * 200;
    assert!(
        heartbeat_budget <= elapsed.as_millis(),
        "心跳則數 × 200ms({heartbeat_budget}ms) 超過實際時間({}ms)",
        elapsed.as_millis()
    );
}
