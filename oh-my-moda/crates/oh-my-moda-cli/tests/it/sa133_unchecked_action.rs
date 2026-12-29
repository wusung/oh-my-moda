//! SA-133 / REQ-124：`-p` 在 auto mode 無法核實動作時以失敗結束。
//!
//! - (a) auto mode＋分類器回覆無法解析（無法核實）→ 退出碼 1、result `is_error: true`、
//!   subtype `error_during_execution`、`errors` 含 "auto mode could not verify action"
//!   與工具名稱；text 輸出同樣退出碼 1（AC-124-01／05）。
//! - (b) `CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1`（或 `true`）→ 退回舊行為：退出碼 0、
//!   `is_error: false`（AC-124-02）。
//! - (c) auto mode 未啟用 → 不呼叫分類器、不觸發（AC-124-04）。
//!
//! 所有流量送往 127.0.0.1 的腳本化 mock（主模型與分類器共用同一端點，依序回覆）；
//! HOME、記憶目錄、工作目錄皆為 tempdir，不碰真實 ~/.ommd、~/.claude、~/.moda。

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const AUTO_SETTINGS: &str = r#"{"permissions":{"mode":"Auto"}}"#;
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[derive(Clone)]
struct Scripted {
    sse: String,
    json: String,
}

/// Spawn a mock Anthropic Messages API. Request bodies are recorded.
/// Responds with SSE when the request contains `"stream":true`, otherwise a
/// plain JSON Messages API response.
fn start_sse_mock(responses: Vec<Scripted>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().expect("local addr").port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut idx = 0usize;
        for stream in listener.incoming().take(32) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let mut buf = Vec::with_capacity(4096);
            let mut tmp = [0u8; 8192];
            let mut content_length: Option<usize> = None;
            loop {
                match stream.read(&mut tmp) {
                    Ok(0) => break,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        if content_length.is_none() {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                let headers = String::from_utf8_lossy(&buf[..pos]);
                                for line in headers.lines() {
                                    let lower = line.to_ascii_lowercase();
                                    if let Some(v) = lower.strip_prefix("content-length:") {
                                        content_length = v.trim().parse::<usize>().ok();
                                    }
                                }
                                if content_length.is_none() {
                                    content_length = Some(0);
                                }
                            }
                        }
                        if let Some(cl) = content_length {
                            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                                if buf.len() >= pos + 4 + cl {
                                    break;
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            // D-060：ommd 先打 GET /v1/models 取模型上限；回 404（＝清單沒有上限），不佔腳本回覆
            if buf.starts_with(b"GET ") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
                let _ = stream.flush();
                continue;
            }
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                let body = String::from_utf8_lossy(&buf[pos + 4..]).to_string();
                reqs.lock().unwrap().push(body);
            }
            let scripted = responses
                .get(idx)
                .cloned()
                .unwrap_or_else(|| sse_text("(mock script exhausted)", 1, 1));
            let wants_stream = find_subslice(&buf, b"\"stream\":true").is_some()
                || find_subslice(&buf, b"\"stream\": true").is_some();
            let (ctype, body) = if wants_stream {
                ("text/event-stream", scripted.sse)
            } else {
                ("application/json", scripted.json)
            };
            idx += 1;
            let resp = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                ctype,
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn sse_message(events: Vec<serde_json::Value>) -> String {
    events
        .into_iter()
        .map(|ev| {
            let ty = ev["type"].as_str().unwrap_or("message").to_string();
            format!("event: {}\ndata: {}\n\n", ty, ev)
        })
        .collect()
}

/// A minimal complete SSE stream plus the equivalent plain JSON response
/// for one assistant text turn.
fn sse_text(text: &str, input_tokens: u64, output_tokens: u64) -> Scripted {
    let sse = sse_message(vec![
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":input_tokens,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":text}}),
        serde_json::json!({"type":"content_block_stop","index":0}),
        serde_json::json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":output_tokens}}),
        serde_json::json!({"type":"message_stop"}),
    ]);
    let json = serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "text", "text": text}],
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {"input_tokens": input_tokens, "output_tokens": output_tokens}
    })
    .to_string();
    Scripted { sse, json }
}

fn sse_tool_use(id: &str, name: &str, partial_json_chunks: &[&str]) -> Scripted {
    let input_raw: String = partial_json_chunks.concat();
    let input_value: serde_json::Value =
        serde_json::from_str(&input_raw).expect("tool_use input must be valid JSON");
    let mut events = vec![
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":11,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":id,"name":name,"input":{}}}),
    ];
    for chunk in partial_json_chunks {
        events.push(serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":chunk}}));
    }
    events.push(serde_json::json!({"type":"content_block_stop","index":0}));
    events.push(serde_json::json!({"type":"message_delta","delta":{"stop_reason":"tool_use","stop_sequence":null},"usage":{"output_tokens":20}}));
    events.push(serde_json::json!({"type":"message_stop"}));
    let sse = sse_message(events);
    let json = serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "tool_use", "id": id, "name": name, "input": input_value}],
        "stop_reason": "tool_use",
        "stop_sequence": null,
        "usage": {"input_tokens": 11, "output_tokens": 20}
    })
    .to_string();
    Scripted { sse, json }
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
    requests: Vec<String>,
    marker_exists: bool,
}

/// 以 `--print` 跑一次：模型先要求 Bash `touch <marker>`，之後依 `script` 回覆。
/// D-070：不帶 `--permission-prompts`（`-p` 預設 deny）；明示 `--permission-prompts auto` 會跳過分類器。
fn run_print(tag: &str, settings: Option<&str>, format: &str, envs: &[(&str, &str)], script: Vec<Scripted>) -> Run {
    run_print_args(tag, settings, format, envs, &[], script)
}

fn run_print_args(tag: &str, settings: Option<&str>, format: &str, envs: &[(&str, &str)], args: &[&str], script: Vec<Scripted>) -> Run {
    let home = tempfile::Builder::new().prefix(&format!("ommd-sa133-{tag}-home-")).tempdir().unwrap();
    let memory = tempfile::Builder::new().prefix(&format!("ommd-sa133-{tag}-mem-")).tempdir().unwrap();
    let work: TempDir = tempfile::Builder::new().prefix(&format!("ommd-sa133-{tag}-work-")).tempdir().unwrap();
    let marker = work.path().join("marker.txt");
    let input = serde_json::json!({"command": format!("sh -c 'touch {}'", marker.display())}).to_string();
    let mut full = vec![sse_tool_use("toolu_sa133", "bash", &[&input])];
    full.extend(script);
    let (port, requests) = start_sse_mock(full);
    let mut cmd = Command::new(BIN);
    cmd.arg("--print")
        .arg("run the requested tool then reply done")
        .arg("--output-format")
        .arg(format)
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", memory.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda") // D-064: no implicit default model
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .env_remove("CLAUDE_CODE_AUTO_MODE_MODEL")
        .env_remove("CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match settings {
        Some(content) => {
            let path = home.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            cmd.env("OMMD_SETTINGS_FILE", &path);
        }
        None => {
            cmd.env_remove("OMMD_SETTINGS_FILE");
        }
    }
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run ommd");
    let reqs = requests.lock().unwrap().clone();
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        requests: reqs,
        marker_exists: marker.exists(),
    }
}

/// 主模型 tool_use → 分類器回覆無法解析 → 主模型收尾。
fn unchecked_script() -> Vec<Scripted> {
    vec![sse_text("I am not sure", 1, 1), sse_text("done", 1, 1)]
}

fn result_event(stdout: &str) -> serde_json::Value {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v.get("type").and_then(|t| t.as_str()) == Some("result"))
        .last()
        .unwrap_or_else(|| panic!("no result event in stdout: {stdout}"))
}

#[test]
fn sa133_a_json_unchecked_action_fails_run() {
    let r = run_print("a-json", Some(AUTO_SETTINGS), "json", &[], unchecked_script());
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    let res = result_event(&r.stdout);
    assert_eq!(res["is_error"], true, "{res}");
    assert_eq!(res["subtype"], "error_during_execution", "{res}");
    let err = res["errors"][0].as_str().unwrap_or_default();
    assert!(err.contains("auto mode could not verify action") && err.contains("bash"), "{res}");
    assert!(!r.marker_exists, "unchecked action must not run");
    assert!(r.requests.iter().any(|b| b.contains("permission classifier")), "classifier must be consulted");
}

#[test]
fn sa133_a_stream_json_unchecked_action_fails_run() {
    let r = run_print("a-stream", Some(AUTO_SETTINGS), "stream-json", &[], unchecked_script());
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    let res = result_event(&r.stdout);
    assert_eq!(res["is_error"], true, "{res}");
    assert!(r.stdout.lines().any(|l| l.contains("\"type\":\"assistant\"")), "earlier stream events stay emitted");
}

#[test]
fn sa133_a_text_unchecked_action_exit_1_with_signal() {
    let r = run_print("a-text", Some(AUTO_SETTINGS), "text", &[], unchecked_script());
    assert_eq!(r.code, 1, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.stdout.contains("done"), "answer still printed: {}", r.stdout);
    assert!(r.stderr.contains("auto mode could not verify action bash"), "stderr={}", r.stderr);
}

#[test]
fn sa133_b_env_opt_out_restores_previous_behavior() {
    for val in ["1", "true"] {
        let r = run_print(
            "b-env",
            Some(AUTO_SETTINGS),
            "json",
            &[("CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR", val)],
            unchecked_script(),
        );
        assert_eq!(r.code, 0, "val={val} stdout={} stderr={}", r.stdout, r.stderr);
        let res = result_event(&r.stdout);
        assert_eq!(res["is_error"], false, "{res}");
        assert_eq!(res["subtype"], "success", "{res}");
        assert!(!r.marker_exists, "opt-out must not relax fail-closed denial");
    }
}

#[test]
fn sa133_c_auto_mode_off_does_not_trigger() {
    let r = run_print("c-off", None, "json", &[], vec![sse_text("done", 1, 1)]);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    let res = result_event(&r.stdout);
    assert_eq!(res["is_error"], false, "{res}");
    assert!(!r.requests.iter().any(|b| b.contains("permission classifier")), "no classifier outside auto mode");
}

// ---- D-070：明示 --permission-prompts auto 不走分類器；分類器拒絕如實說明（共用上方 mock） ----
const D070_SETTINGS: &str = r#"{"permissions":{"defaultMode":"auto"}}"#;

#[test]
fn d070_a_explicit_prompts_auto_runs_tool_without_classifier() {
    let r = run_print_args("d070-a", Some(D070_SETTINGS), "json", &[], &["--permission-prompts", "auto"], vec![sse_text("done", 1, 1)]);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
    assert!(r.marker_exists, "explicit --permission-prompts auto must run the tool");
    assert!(!r.requests.iter().any(|b| b.contains("permission classifier")), "classifier must not be consulted");
    assert!(r.stderr.contains("auto-approved"), "existing warning kept: {}", r.stderr);
}

#[test]
fn d070_b_classifier_deny_tool_result_explains_reason_and_override() {
    let script = vec![sse_text("deny", 1, 1), sse_text("done", 1, 1)];
    let r = run_print("d070-b", Some(D070_SETTINGS), "json", &[], script);
    assert!(!r.marker_exists, "classifier deny must not run the tool");
    assert!(r.requests.iter().any(|b| b.contains("permission classifier")), "classifier must be consulted");
    let follow_up = r.requests.last().expect("follow-up request after tool_result");
    assert!(follow_up.contains("分類器拒絕"), "tool_result must state the classifier denial: {follow_up}");
    assert!(follow_up.contains("--permission-mode bypassPermissions") && follow_up.contains("acceptEdits"), "{follow_up}");
    assert!(r.stderr.contains("decided by the permission classifier"), "startup notice on stderr: {}", r.stderr);
    assert!(!r.stderr.contains("auto-approved"), "no auto-approved claim without the flag: {}", r.stderr);
    assert!(!r.stdout.contains("permission classifier;"), "notice must not leak into json stdout: {}", r.stdout);
}

// ---- D-125：分類器回空白或只回 thinking 區塊時不得放行（撤回 PR #566） ----

/// 只有 thinking 區塊、沒有文字的回覆；thinking 內容含 "allow" 也不算 verdict。
fn sse_thinking_only() -> Scripted {
    let thinking = "I should allow this";
    let sse = sse_message(vec![
        serde_json::json!({"type":"message_start","message":{"id":"msg_mock","type":"message","role":"assistant","model":"mock-model","content":[],"stop_reason":null,"usage":{"input_tokens":1,"output_tokens":1}}}),
        serde_json::json!({"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":""}}),
        serde_json::json!({"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":thinking}}),
        serde_json::json!({"type":"content_block_stop","index":0}),
        serde_json::json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":1}}),
        serde_json::json!({"type":"message_stop"}),
    ]);
    let json = serde_json::json!({
        "id": "msg_mock",
        "type": "message",
        "role": "assistant",
        "model": "mock-model",
        "content": [{"type": "thinking", "thinking": thinking, "signature": ""}],
        "stop_reason": "end_turn",
        "stop_sequence": null,
        "usage": {"input_tokens": 1, "output_tokens": 1}
    })
    .to_string();
    Scripted { sse, json }
}

#[test]
fn d125_blank_or_thinking_only_classifier_reply_does_not_run_tool() {
    let cases = [("empty", sse_text("", 1, 1)), ("blank", sse_text(" \n", 1, 1)), ("thinking", sse_thinking_only())];
    for (name, reply) in cases {
        let r = run_print(&format!("d125-{name}"), Some(AUTO_SETTINGS), "json", &[], vec![reply, sse_text("done", 1, 1)]);
        assert!(r.requests.iter().any(|b| b.contains("permission classifier")), "{name}: classifier must be consulted");
        assert!(!r.marker_exists, "{name}: unverified action must not run");
        assert_eq!(r.code, 1, "{name}: stdout={} stderr={}", r.stdout, r.stderr);
        assert_eq!(result_event(&r.stdout)["is_error"], true, "{name}: {}", r.stdout);
    }
}

#[test]
fn d125_explicit_allow_still_runs_tool() {
    let script = vec![sse_text("allow", 1, 1), sse_text("done", 1, 1)];
    let r = run_print("d125-allow", Some(AUTO_SETTINGS), "json", &[], script);
    assert!(r.requests.iter().any(|b| b.contains("permission classifier")), "classifier must be consulted");
    assert!(r.marker_exists, "classifier allow must run the tool: {}", r.stderr);
    assert_eq!(r.code, 0, "stdout={} stderr={}", r.stdout, r.stderr);
}
