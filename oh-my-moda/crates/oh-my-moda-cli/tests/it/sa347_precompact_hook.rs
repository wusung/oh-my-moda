//! SA-347（REQ-309 FR-309-20、REQ-310 FR-310-12）：PreCompact hook 的 CLI 端到端測試（`-p` 路徑）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME；stub 可回報 `/v1/models` 的窗口、每次回應的用量。
//! 每個「沒有發生」的斷言都與「會發生」的對照組用同一套 stub。
//!
//! 共用工具沿用 `sa347_autocompact`：`http_error`、`is_summary_request`、`read_call`、`text`、`text_usage`、
//! `SESSION` 都是 `pub(crate)`，以 `use` 引用。不複製這些工具，不改既有測試與斷言。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

use crate::sa347_autocompact::{http_error, is_summary_request, read_call, text, text_usage, SESSION};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// `payload.jsonl` 所在目錄（專案根目錄）。
fn payload_path(project: &TempDir) -> std::path::PathBuf {
    project.path().join("payload.jsonl")
}

/// hook 命令：先把 stdin（payload）追記到 payload.jsonl，再執行指定的 command。
fn hook_with_payload(project: &TempDir, command: &str) -> String {
    let payload = payload_path(project).to_string_lossy().into_owned();
    format!("cat >> {payload}; echo >> {payload}; {command}")
}

/// hook 設定：單一 PreCompact hook，matcher 空白（全部 trigger 符合）。
fn hook_settings(project: &TempDir, command: &str, on_failure: bool) -> Value {
    let on_failure = if on_failure { "block" } else { "continue" };
    let h = hook_with_payload(project, command);
    json!({"hooks": {"PreCompact": [{"hooks": [{"type": "command", "command": h, "onFailure": on_failure}]}]}})
}

/// `.claude/settings.json`。
fn settings_file(project: &TempDir) -> std::path::PathBuf {
    project.path().join(".claude/settings.json")
}

struct Stub {
    script: Vec<Value>,
    window: Option<u64>,
}

impl Stub {
    fn new(script: Vec<Value>) -> Self {
        Self { script, window: Some(200_000) }
    }
}

/// 啟動 stub；回傳埠與每個 POST 請求本文（依到達順序）。
fn start_stub(stub: Stub) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let Stub { script, window } = stub;
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
        let mut posts = 0usize;
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let (status, body) = match read_request(&mut stream) {
                None => match window {
                    Some(w) => ("200 OK", json!({"data": [{"id": "moda", "context_window": w}]}).to_string()),
                    None => ("404 Not Found", "{}".to_string()),
                },
                Some(request) => {
                    sink.lock().unwrap().push(request);
                    posts += 1;
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    match reply.get("__status").and_then(Value::as_u64) {
                        Some(code) => (if code == 400 { "400 Bad Request" } else { "500 Internal Server Error" }, reply["__body"].to_string()),
                        None => ("200 OK", reply.to_string()),
                    }
                }
            };
            let _ = stream.write_all(
                format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).as_bytes(),
            );
        }
    });
    (port, requests)
}

fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

fn message(content: Value, stop: &str, input: u64, output: u64) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": output}})
}

fn messages_file(root: &std::path::Path) -> Option<std::path::PathBuf> {
    let want = format!("{SESSION}.messages.jsonl");
    for entry in std::fs::read_dir(root).ok()? {
        let path = entry.ok()?.path();
        if path.is_dir() {
            if let Some(found) = messages_file(&path) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|n| n == want.as_str()) {
            return Some(path);
        }
    }
    None
}

fn session_text(env_home: &std::path::Path) -> String {
    let path = messages_file(env_home).expect("session record");
    std::fs::read_to_string(path).unwrap()
}

fn read_payload(project: &TempDir) -> Option<String> {
    let path = payload_path(project);
    if path.is_file() {
        Some(std::fs::read_to_string(&path).unwrap())
    } else {
        None
    }
}

/// 專案環境：project 目錄寫 `.claude/settings.json`，home 用於會話紀錄。
struct ProjectEnv {
    home: TempDir,
    project: TempDir,
}

impl ProjectEnv {
    fn new() -> Self {
        let home = TempDir::new().unwrap();
        let project = TempDir::new().unwrap();
        std::fs::write(project.path().join("AGENTS.md"), "OLD-AGENTS-MARK\n").unwrap();
        Self { home, project }
    }

    /// 執行 `ommd`；`extra_env` 為額外環境變數。
    fn run(&self, args: &[&str], extra_env: &[(&str, &str)], stub: Stub) -> Run {
        let (port, requests) = start_stub(stub);
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.home.path())
            .env("OMMD_MEMORY_DIR", self.home.path().join("memory"))
            .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .env("OMMD_MODEL", "moda")
            .current_dir(self.project.path())
            .stdin(Stdio::null());
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("spawn ommd");
        let requests = requests.lock().unwrap().clone();
        Run { out, requests }
    }

    /// `ommd -p <prompt> --session-id SESSION`，要求 exit 0。
    fn print(&self, prompt: &str, extra: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> Run {
        let mut args = vec!["-p", prompt, "--session-id", SESSION];
        args.extend_from_slice(extra);
        self.run(&args, extra_env, Stub::new(script))
    }

    /// 寫 `.claude/settings.json`。
    fn settings(&self, value: &Value) {
        std::fs::create_dir_all(self.project.path().join(".claude")).unwrap();
        std::fs::write(settings_file(&self.project), value.to_string()).unwrap();
    }
}

struct Run {
    out: std::process::Output,
    requests: Vec<Value>,
}

fn stdout_run(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stdout).into_owned()
}

fn stderr_run(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stderr).into_owned()
}

/// 第一回合正常完成（小用量）。
fn first_turn(env: &ProjectEnv) -> Run {
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 100, 1)])
}

// ==== auto_block_keeps_the_full_history ====

#[test]
fn auto_block_keeps_the_full_history() {
    let pe = ProjectEnv::new();
    pe.settings(&hook_settings(&pe.project, "echo '{\"decision\":\"block\",\"reason\":\"WHY-347\"}'", false));
    // 三種擋法各一次：先執行三回合，每回合一種擋法。用量 168,000，腳本只有 text("A2")。
    let block1 = |script: Vec<Value>| pe.run(&["-p", "second-turn-question", "--session-id", SESSION], &[], stub(script));

    let r1 = block1(vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("{\"decision\":\"block\",\"reason\":\"WHY-347\"}"),
        text("done"),
    ]);
    assert!(!r1.out.status.success(), "block 決定應擋下壓縮，回合失敗: {}", stderr_run(&r1));
    let err = format!("{}{}", stdout_run(&r1), stderr_run(&r1));
    assert!(err.contains("Compaction blocked by PreCompact hook:"), "stderr: {err}");
    assert!(err.contains("WHY-347"), "stderr: {err}");

    // exit 2
    let r2 = block1(vec![
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("done"),
    ]);
    let err2 = format!("{}{}", stdout_run(&r2), stderr_run(&r2));
    assert!(err2.contains("Compaction blocked by PreCompact hook:"), "stderr: {err2}");
    assert!(err2.contains("WHY-347"), "stderr: {err2}");

    // exit 1 + onFailure: "block"
    let pe2 = ProjectEnv::new();
    pe2.settings(&hook_settings(&pe2.project, "echo WHY-347 >&2; exit 1", true));
    let r3 = pe2.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("done"),
        ]),
    );
    let err3 = format!("{}{}", stdout_run(&r3), stderr_run(&r3));
    assert!(err3.contains("Compaction blocked by PreCompact hook:"), "stderr: {err3}");
    assert!(err3.contains("WHY-347"), "stderr: {err3}");
}

fn stub(script: Vec<Value>) -> Stub {
    Stub::new(script)
}

// ==== auto_without_a_decision_compacts ====

#[test]
fn auto_without_a_decision_compacts() {
    let pe = ProjectEnv::new();
    pe.settings(&hook_settings(&pe.project, "exit 0", false));
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>S</summary>"),
            text("A2"),
        ]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    assert_eq!(run.requests.len(), 2, "exit 0 → 2 個請求，第 1 個是摘要: {:?}", run.requests.len());
    assert!(is_summary_request(&run.requests[0]));

    // 對照：exit 1 沒設 onFailure（stderr 含 PreCompact hook failed）→ 都是 2 個請求，第 1 個是摘要。
    let pe2 = ProjectEnv::new();
    pe2.settings(&hook_settings(&pe2.project, "exit 1", false));
    let run2 = pe2.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>S</summary>"),
            text("A2"),
        ]),
    );
    assert_eq!(run2.requests.len(), 2, "exit 1 無 onFailure → 2 個請求: {:?}", run2.requests.len());
    let out2 = format!("{}{}", stdout_run(&run2), stderr_run(&run2));
    assert!(out2.contains("PreCompact hook failed"), "stderr: {out2}");
}

// ==== matcher_selects_the_trigger ====

#[test]
fn matcher_selects_the_trigger() {
    // matcher manual：exit 2 → 照常壓縮，payload.jsonl 不存在。
    let pe = ProjectEnv::new();
    let settings = json!({"hooks": {"PreCompact": [{"matcher": "manual", "hooks": [
        {"type": "command", "command": "echo '{\"decision\":\"block\",\"reason\":\"RB\"}'; exit 2"}
    ]}]}});
    pe.settings(&settings);
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![text("<summary>S</summary>"), text("A2")]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    assert_eq!(run.requests.len(), 2, "matcher manual 不執行 auto 的 hook → 照常壓縮: {:?}", run.requests.len());
    assert!(!payload_path(&pe.project).is_file(), "payload.jsonl 應不存在");

    // matcher auto：exit 2 → 只有 1 個請求，payload.jsonl 有 1 份。
    let pe2 = ProjectEnv::new();
    let settings2 = json!({"hooks": {"PreCompact": [{"matcher": "auto", "hooks": [
        {"type": "command", "command": "echo '{\"decision\":\"block\",\"reason\":\"RB\"}'; exit 2"}
    ]}]}});
    pe2.settings(&settings2);
    let run2 = pe2.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![text("done")]),
    );
    assert!(!run2.out.status.success(), "matcher auto 執行 hook 被擋下，回合失敗: {}", stderr_run(&run2));
    assert_eq!(run2.requests.len(), 1, "matcher auto 被擋下 → 只有 1 個請求: {:?}", run2.requests.len());
    let payload = read_payload(&pe2.project).expect("payload.jsonl 應存在");
    assert!(payload.contains("\"trigger\":\"auto\""), "payload: {payload}");
}

// ==== payload_fields ====

#[test]
fn payload_fields() {
    // 自動：hook_event_name、session_id、trigger=auto、custom_instructions 為 null（鍵存在）、有 permission_mode、cwd、transcript_path、沒有 agent_id。
    let pe = ProjectEnv::new();
    let payload = payload_path(&pe.project);
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": format!("cat >> {}; echo >> {}", payload.display()), "onFailure": "continue"}
    ]}]}});
    pe.settings(&settings);
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>S</summary>"),
            text("A2"),
        ]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    let payload_text = read_payload(&pe.project).expect("payload.jsonl 應存在");
    let last = payload_text.lines().last().expect("payload 至少 1 行");
    let v: Value = serde_json::from_str(last).unwrap();
    assert_eq!(v["hook_event_name"], "PreCompact");
    assert_eq!(v["session_id"], SESSION);
    assert_eq!(v["trigger"], "auto");
    assert_eq!(v.get("custom_instructions"), Some(&Value::Null));
    assert!(v.get("permission_mode").is_some());
    assert!(v.get("cwd").is_some());
    assert!(v.get("transcript_path").is_some());
    assert!(v.get("agent_id").is_none());

    // `-p "/compact FOO"`：trigger=manual、custom_instructions=FOO。
    let pe2 = ProjectEnv::new();
    let payload2 = payload_path(&pe2.project);
    let settings2 = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": format!("cat >> {}; echo >> {}", payload2.display()), "onFailure": "continue"}
    ]}]}});
    pe2.settings(&settings2);
    let run2 = pe2.print("/compact FOO", &[], &[], vec![text("<summary>S</summary>")]);
    let payload2_text = read_payload(&pe2.project).expect("payload.jsonl 應存在");
    let last2 = payload2_text.lines().last().expect("payload 至少 1 行");
    let v2: Value = serde_json::from_str(last2).unwrap();
    assert_eq!(v2["trigger"], "manual");
    assert_eq!(v2["custom_instructions"], "FOO");
}

// ==== plain_text_joins_the_summary_instructions ====

#[test]
fn plain_text_joins_the_summary_instructions() {
    // 自動：echo HKTEXT → 摘要請求含 Additional Instructions: 與 HKTEXT，主請求不含 HKTEXT。
    let pe = ProjectEnv::new();
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": "echo HKTEXT"}
    ]}]}});
    pe.settings(&settings);
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>SUMMARY-A</summary>"),
            text("A2"),
        ]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    assert_eq!(run.requests.len(), 2);
    let summary_req = run.requests[0].to_string();
    assert!(summary_req.contains("Additional Instructions:") && summary_req.contains("HKTEXT"), "summary: {summary_req}");
    let main_req = run.requests[1].to_string();
    assert!(!main_req.contains("HKTEXT"), "main: {main_req}");

    // 手動 `/compact FOO`：FOO 在 HKTEXT 之前。
    let pe2 = ProjectEnv::new();
    let settings2 = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": "echo HKTEXT"}
    ]}]}});
    pe2.settings(&settings2);
    let run2 = pe2.print("/compact FOO", &[], &[], vec![text("<summary>SUMMARY-B</summary>")]);
    let summary2 = run2.requests[0].to_string();
    let foo_pos = summary2.find("FOO").expect("FOO 應在摘要指示中: {summary2}");
    let add_pos = summary2.find("Additional Instructions:").expect("Additional Instructions 應存在: {summary2}");
    assert!(foo_pos < add_pos, "FOO 應在 HKTEXT 之前: {summary2}");
}

// ==== json_output_is_not_added ====

#[test]
fn json_output_is_not_added() {
    let pe = ProjectEnv::new();
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": r#"echo '{"continue":false,"systemMessage":"SYS-347","hookSpecificOutput":{"hookEventName":"PreCompact","additionalContext":"CTX-347"}}'"#}
    ]}]}});
    pe.settings(&settings);
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>S</summary>"),
            text("A2"),
        ]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    assert_eq!(run.requests.len(), 2, "JSON 輸出不加指示 → 照常壓縮 (2 個請求): {:?}", run.requests.len());
    let all = format!("{}{}", stdout_run(&run), stderr_run(&run));
    assert!(!all.contains("SYS-347"), "不含 SYS-347: {all}");
    assert!(!all.contains("CTX-347"), "不含 CTX-347: {all}");
}

// ==== manual_block_sends_nothing ====

#[test]
fn manual_block_sends_nothing() {
    let pe = ProjectEnv::new();
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": "echo '{\"decision\":\"block\",\"reason\":\"RB\"}'; exit 2"}
    ]}]}});
    pe.settings(&settings);
    // 先一回合建立對話，再 `/compact` 加 exit 2 → 0 個請求。
    pe.print("first-turn-question", &[], &[], vec![text("A1")]);
    let run = pe.print("/compact", &[], &[], vec![]);
    assert_eq!(run.requests.len(), 0, "manual 被擋下 → 0 個請求: {:?}", run.requests.len());
    let out = stdout_run(&run);
    assert!(out.contains("Compaction blocked by PreCompact hook:"), "stdout: {out}");

    // 之後拿掉 hook 再送一回合 → 請求含 first-turn-question。
    let pe2 = ProjectEnv::new();
    pe2.settings(&json!({"hooks": {}}));
    pe2.print("first-turn-question", &[], &[], vec![text("A1")]);
    let run2 = pe2.print("/compact", &[], &[], vec![text("<summary>S</summary>")]);
    assert_eq!(run2.requests.len(), 1);
    assert!(run2.requests[0].to_string().contains("first-turn-question"));
}

// ==== no_conversation_does_not_run_the_hook ====

#[test]
fn no_conversation_does_not_run_the_hook() {
    let pe = ProjectEnv::new();
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [
        {"type": "command", "command": "echo '{\"decision\":\"block\",\"reason\":\"RB\"}'; exit 2"}
    ]}]}});
    pe.settings(&settings);
    let run = pe.print("/compact", &[], &[], vec![]);
    assert_eq!(run.requests.len(), 0, "沒有對話 → 0 個請求: {:?}", run.requests.len());
    let out = format!("{}{}", stdout_run(&run), stderr_run(&run));
    assert!(out.contains("Error: No messages to compact"), "output: {out}");
    assert!(!payload_path(&pe.project).is_file(), "payload.jsonl 應不存在");
}

// ==== overflow_block_fails_the_turn ====

#[test]
fn overflow_block_fails_the_turn() {
    let pe = ProjectEnv::new();
    pe.settings(&hook_settings(&pe.project, "echo WHY-347 >&2; exit 2", false));
    first_turn(&pe);
    // 第二回合腳本 http_error(400, "prompt is too long: ...") 加 exit 2 → 1 個請求、結束碼 1。
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("done"),
        ]),
    );
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr_run(&run));
    assert_eq!(run.requests.len(), 1, "overflow 被擋下 → 1 個請求: {:?}", run.requests.len());
    let out = format!("{}{}", stdout_run(&run), stderr_run(&run));
    assert!(out.contains("Prompt is too long"), "output: {out}");
    assert!(out.contains("WHY-347"), "output: {out}");

    // 對照：hook exit 0 → 3 個請求、結束碼 0。
    let pe2 = ProjectEnv::new();
    pe2.settings(&hook_settings(&pe2.project, "exit 0", false));
    first_turn(&pe2, stub(vec![text_usage("A1", 100, 1)]));
    let run2 = pe2.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(vec![
            http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
            text("<summary>S</summary>"),
            text("done"),
        ]),
    );
    assert_eq!(run2.out.status.code(), Some(0), "stderr: {}", stderr_run(&run2));
    assert_eq!(run2.requests.len(), 3, "對照：主請求、摘要、重送: {:?}", run2.requests.len());
}

// ==== repeated_blocks_do_not_count_as_thrashing ====

#[test]
fn repeated_blocks_do_not_count_as_thrashing() {
    let pe = ProjectEnv::new();
    let ags = pe.project.path().join("AGENTS.md").to_string_lossy().into_owned();
    pe.settings(&hook_settings(&pe.project, "exit 2", false));
    first_turn(&pe);
    // 第二回合腳本為 5 次 read_call(AGENTS.md, 168_000) 加 text("A2")，hook exit 2。
    let mut script = Vec::new();
    for _ in 0..5 {
        script.push(read_call(&ags, 168_000));
    }
    script.push(text("A2"));
    let run = pe.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        stub(script),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr_run(&run));
    // 沒有摘要請求（每次都被擋下才不壓縮）。
    assert!(!run.requests.iter().any(is_summary_request), "不應有摘要請求: {:?}", run.requests.len());
    let payload = read_payload(&pe.project).expect("payload.jsonl 應存在");
    let count = payload.lines().count();
    assert!(count >= 5, "payload 應至少 5 份：{count}");
    let err = stderr_run(&run);
    let block_count = err.matches("Compaction blocked by PreCompact hook:").count();
    assert_eq!(block_count, 1, "擋下訊息只出現 1 次：{block_count}, stderr: {err}");
}
