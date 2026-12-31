//! SA-347（REQ-310 批次 2a）：自動壓縮的 CLI 端到端測試（`-p` 路徑）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME；stub 可回報 `/v1/models` 的窗口、每次回應的用量，
//! 並可在指定的請求到達時執行 hook（用來模擬壓縮期間專案指示檔被改寫）。不碰真實端點或金鑰。
//! 每個「沒有發生」的斷言都與「會發生」的對照組用同一套 stub。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_ommd");
pub(crate) const SESSION: &str = "5a347b34-7b34-4b34-8b34-000000000347";
const OLD: &str = "OLD-AGENTS-MARK";
const NEW: &str = "NEW-AGENTS-MARK";

/// 讀完一個 HTTP 請求；GET 回 `None`（並由呼叫端決定回覆）。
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

/// 腳本與設定。`window`：`/v1/models` 回報的窗口（`None` → 404，窗口取不到）。
/// `hook`：第 n 個 POST 請求抵達時執行（在回覆之前）。
pub(crate) struct Stub {
    pub(crate) script: Vec<Value>,
    pub(crate) window: Option<u64>,
    pub(crate) hook: Option<(usize, Box<dyn Fn() + Send>)>,
}

impl Stub {
    pub(crate) fn new(script: Vec<Value>) -> Self {
        Self { script, window: Some(200_000), hook: None }
    }
}

/// 啟動 stub；回傳埠與每個 POST 請求本文（依到達順序）。
pub(crate) fn start_stub(stub: Stub) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let Stub { script, window, hook } = stub;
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
                    if let Some((n, f)) = &hook {
                        if posts == *n {
                            f();
                        }
                    }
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

fn message(content: Value, stop: &str, input: u64, output: u64) -> Value {
    json!({"id": "msg", "type": "message", "role": "assistant", "model": "stub", "content": content,
        "stop_reason": stop, "usage": {"input_tokens": input, "output_tokens": output}})
}

/// 文字回覆，用量 `input`／1。
pub(crate) fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", 1, 1)
}

/// 文字回覆，指定輸入與輸出用量。
pub(crate) fn text_usage(t: &str, input: u64, output: u64) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", input, output)
}

/// 工具呼叫回覆（`read`），指定輸入用量。
pub(crate) fn read_call(path: &str, input: u64) -> Value {
    message(json!([{"type": "tool_use", "id": "toolu_r", "name": "read", "input": {"path": path}}]), "tool_use", input, 1)
}

/// 非 200 回覆：`__status` 與 `__body`。
pub(crate) fn http_error(code: u64, message: &str) -> Value {
    json!({"__status": code, "__body": {"type": "error", "error": {"type": "invalid_request_error", "message": message}}})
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

pub(crate) struct Env {
    home: TempDir,
    pub(crate) project: TempDir,
}

pub(crate) struct Run {
    pub(crate) out: Output,
    pub(crate) requests: Vec<Value>,
}

impl Env {
    pub(crate) fn new() -> Self {
        let env = Self { home: tempfile::tempdir().unwrap(), project: tempfile::tempdir().unwrap() };
        std::fs::write(env.project.path().join("AGENTS.md"), format!("{OLD}\n")).unwrap();
        env
    }

    /// 以隔離環境執行 `ommd`；`extra_env` 為額外環境變數。
    pub(crate) fn run(&self, args: &[&str], extra_env: &[(&str, &str)], stub: Stub) -> Run {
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
    pub(crate) fn print(&self, prompt: &str, extra: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> Run {
        let mut args = vec!["-p", prompt, "--session-id", SESSION];
        args.extend_from_slice(extra);
        let run = self.run(&args, extra_env, Stub::new(script));
        assert!(run.out.status.success(), "stderr: {}", String::from_utf8_lossy(&run.out.stderr));
        run
    }

    fn session_text(&self) -> String {
        let path = messages_file(self.home.path()).expect("session record");
        std::fs::read_to_string(path).unwrap()
    }
}

pub(crate) fn stdout(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stdout).into_owned()
}

pub(crate) fn stderr(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stderr).into_owned()
}

/// 第一回合回報 `prior` 輸入 token，第二回合送出；回傳第二回合的 run。
pub(crate) fn second_turn_after(env: &Env, prior: u64, extra: &[&str], extra_env: &[(&str, &str)], second_script: Vec<Value>) -> Run {
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", prior, 1)]);
    env.print("second-turn-question", extra, extra_env, second_script)
}

pub(crate) fn is_summary_request(req: &Value) -> bool {
    req.to_string().contains("<summary>")
}

// ---- 門檻（FR-310-07；窗口 200,000 → 167,000）----

#[test]
fn turn_start_threshold_166k_no_summary_and_168k_summarizes() {
    // 對照組：166,000（含新訊息仍 < 167,000）→ 只有主請求。
    let env = Env::new();
    let run = second_turn_after(&env, 166_000, &[], &[], vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "166,000 must not compact");

    // 168,000 → 先摘要，再送主請求；主請求含摘要、不含第一回合原文。
    let env = Env::new();
    let run = second_turn_after(&env, 168_000, &[], &[], vec![text("<summary>SUMMARY-A</summary>"), text("A2")]);
    assert_eq!(run.requests.len(), 2, "168,000 must compact before the main request");
    assert!(is_summary_request(&run.requests[0]));
    let main = run.requests[1].to_string();
    assert!(main.contains("SUMMARY-A") && main.contains("second-turn-question"), "summary then the new prompt verbatim");
    assert!(!main.contains("first-turn-question"), "first turn is replaced by the summary");
    assert!(env.session_text().contains("\"trigger\":\"auto\""), "boundary records the auto trigger");
}

#[test]
fn window_endpoint_missing_uses_assumed_128k() {
    // 窗口取不到 → 128,000，門檻 95,000：90,000 不壓縮、96,000 壓縮。
    let env = Env::new();
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 90_000, 1)]);
    let run = env.run(&["-p", "second-turn-question", "--session-id", SESSION], &[], Stub { script: vec![text("A2")], window: None, hook: None });
    assert_eq!(run.requests.len(), 1, "90,000 must not compact under the assumed 128K window");

    let env = Env::new();
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 96_000, 1)]);
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        Stub { script: vec![text("<summary>S</summary>"), text("A2")], window: None, hook: None },
    );
    assert_eq!(run.requests.len(), 2, "96,000 must compact under the assumed 128K window");
}

#[test]
fn percent_window_uses_effective_window_for_threshold() {
    // `--autocompact 50%`：有效視窗 100,000，門檻 max(67,000, 70,000) = 70,000。
    // 60,000 不壓縮；72,000 壓縮。
    let env = Env::new();
    let run = second_turn_after(&env, 60_000, &["--autocompact", "50%"], &[], vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "60,000 must not compact at 50% of 200K");

    let env = Env::new();
    let run = second_turn_after(&env, 72_000, &["--autocompact", "50%"], &[], vec![text("<summary>S</summary>"), text("A2")]);
    assert_eq!(run.requests.len(), 2, "72,000 must compact at 50% of 200K");
}

// ---- 關閉（FR-310-10）----

#[test]
fn auto_compact_enabled_false_in_settings_disables_auto_compaction() {
    let env = Env::new();
    std::fs::create_dir_all(env.project.path().join(".claude")).unwrap();
    std::fs::write(env.project.path().join(".claude/settings.json"), r#"{"autoCompactEnabled": false}"#).unwrap();
    let run = second_turn_after(&env, 168_000, &[], &[], vec![text_usage("A2", 168_000, 1)]);
    assert_eq!(run.requests.len(), 1, "autoCompactEnabled:false must not compact");

    // 對照組：移除設定後，同一個會話在下一回合壓縮。
    std::fs::remove_file(env.project.path().join(".claude/settings.json")).unwrap();
    let run = env.print("third-turn-question", &[], &[], vec![text("<summary>S</summary>"), text("A3")]);
    assert_eq!(run.requests.len(), 2, "without the setting the same session compacts");
}

#[test]
fn disable_auto_compact_env_disables_auto_compaction() {
    let env = Env::new();
    let run = second_turn_after(&env, 168_000, &[], &[("DISABLE_AUTO_COMPACT", "1")], vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "DISABLE_AUTO_COMPACT=1 must not compact");
}

#[test]
fn disable_compact_env_disables_auto_compaction_and_manual_compact() {
    // FR-310-10：DISABLE_COMPACT 另外關閉 /compact；自動壓縮也一併關閉。
    let env = Env::new();
    let run = second_turn_after(&env, 168_000, &[], &[("DISABLE_COMPACT", "1")], vec![text("A2")]);
    assert_eq!(run.requests.len(), 1, "DISABLE_COMPACT=1 must not compact automatically");

    let run = env.run(&["-p", "/compact", "--session-id", SESSION], &[("DISABLE_COMPACT", "1")], Stub::new(vec![]));
    assert!(stdout(&run).contains("/compact isn't available in this environment."), "stdout: {}", stdout(&run));
    assert!(run.requests.is_empty(), "no request expected");

    // 對照組：不設 DISABLE_COMPACT 時同一個會話會壓縮。
    let env = Env::new();
    let run = second_turn_after(&env, 168_000, &[], &[], vec![text("<summary>S</summary>"), text("A2")]);
    assert_eq!(run.requests.len(), 2, "without DISABLE_COMPACT the session compacts");
}

// ---- 失敗（FR-310-23、24）----

#[test]
fn summary_failure_keeps_the_original_session_record() {
    let env = Env::new();
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 168_000, 1)]);
    let before = env.session_text();
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION],
        &[],
        Stub::new(vec![http_error(400, "invalid request")]),
    );
    assert_eq!(run.out.status.code(), Some(1), "stderr: {}", stderr(&run));
    assert!(
        format!("{}{}", stdout(&run), stderr(&run)).contains("Prompt is too long · automatic compaction failed"),
        "failure message expected; stdout: {} stderr: {}",
        stdout(&run),
        stderr(&run)
    );
    assert_eq!(run.requests.len(), 1, "only the summary request was attempted");
    let after = env.session_text();
    assert!(!after.contains("compact_"), "no compaction line may be written on failure");
    assert!(after.starts_with(&before), "original lines are unchanged");
}

// ---- -p 的 result 計入摘要用量（裁決 13）----

fn result_event(stdout: &str) -> Value {
    stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|v| v["type"] == "result").expect("result event")
}

#[test]
fn print_result_includes_summary_usage() {
    // 主請求 input 7／output 1，摘要請求 input 500／output 3 → result 為 507／4。
    let env = Env::new();
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 168_000, 1)]);
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION, "--output-format", "stream-json"],
        &[],
        Stub::new(vec![text_usage("<summary>S</summary>", 500, 3), text_usage("A2", 7, 1)]),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    let result = result_event(&stdout(&run));
    assert_eq!(result["usage"]["input_tokens"], 507, "result: {result}");
    assert_eq!(result["usage"]["output_tokens"], 4, "result: {result}");

    // 對照組：沒有壓縮時 result 只含主請求。
    let env = Env::new();
    env.print("first-turn-question", &[], &[], vec![text_usage("A1", 1_000, 1)]);
    let run = env.run(
        &["-p", "second-turn-question", "--session-id", SESSION, "--output-format", "stream-json"],
        &[],
        Stub::new(vec![text_usage("A2", 7, 1)]),
    );
    let result = result_event(&stdout(&run));
    assert_eq!(result["usage"]["input_tokens"], 7, "result: {result}");
}

// ---- 中途壓縮後指示檔重新載入（FR-310-17、裁決 12）----

#[test]
fn mid_turn_compaction_reloads_agents_md_for_next_request() {
    // 第一個主請求以 read 工具回報 168,000 → 工具結果後摘要；摘要請求送出時改寫 AGENTS.md。
    // 之後的主請求必須含 NEW、不含 OLD（新內容）。
    let env = Env::new();
    std::fs::write(env.project.path().join("notes.txt"), "notes").unwrap();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    let agents = env.project.path().join("AGENTS.md");
    let stub = Stub {
        script: vec![read_call(&path, 168_000), text("<summary>S</summary>"), read_call(&path, 1), text("done")],
        window: Some(200_000),
        hook: Some((2, Box::new(move || std::fs::write(&agents, format!("{NEW}\n")).unwrap()))),
    };
    let run = env.run(&["-p", "go", "--session-id", SESSION, "--permission-prompts", "auto", "--tools", "default"], &[], stub);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 4, "main, summary, main, main");
    assert!(run.requests[0]["system"].to_string().contains(OLD), "first request uses the file at start");
    assert!(is_summary_request(&run.requests[1]));
    for req in &run.requests[2..] {
        let system = req["system"].to_string();
        assert!(system.contains(NEW) && !system.contains(OLD), "after compaction the new AGENTS.md is used");
    }
}

#[test]
fn without_compaction_agents_md_change_is_not_reloaded() {
    // 對照組：同樣改寫 AGENTS.md，但沒有觸發壓縮 → 後續請求仍是原內容。
    let env = Env::new();
    std::fs::write(env.project.path().join("notes.txt"), "notes").unwrap();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    let agents = env.project.path().join("AGENTS.md");
    let stub = Stub {
        script: vec![read_call(&path, 1), read_call(&path, 1), text("done")],
        window: Some(200_000),
        hook: Some((2, Box::new(move || std::fs::write(&agents, format!("{NEW}\n")).unwrap()))),
    };
    let run = env.run(&["-p", "go", "--session-id", SESSION, "--permission-prompts", "auto", "--tools", "default"], &[], stub);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3);
    let last = run.requests[2]["system"].to_string();
    assert!(last.contains(OLD) && !last.contains(NEW), "no compaction, no reload");
}

// ---- --bare 與 --add-dir（FR-021-04、REQ-015）----

/// 系統提示的段落順序：`Date` → add-dir 指示檔 → `--append-system-prompt`（裁決 12；分段不改變位元組順序）。
fn assert_bare_segment_order(system: &str) {
    let date = system.find("Date:").expect("Date line");
    let add_dir = system.find("ADDDIR-MARK").expect("add-dir instructions");
    let append = system.find("APPEND-MARK").expect("append text");
    assert!(date < add_dir && add_dir < append, "order must be Date < add-dir < append: {system}");
}

#[test]
fn bare_compaction_reloads_only_add_dir_instructions() {
    // 專案 AGENTS.md 不得出現；壓縮前後都只含 --add-dir 的指示檔，且位於 Date 與 append 之間。
    let env = Env::new();
    let add_dir = tempfile::tempdir().unwrap();
    std::fs::write(add_dir.path().join("AGENTS.md"), "ADDDIR-MARK\n").unwrap();
    let dir = add_dir.path().to_string_lossy().into_owned();
    let args = ["-p", "first-turn-question", "--session-id", SESSION, "--bare", "--add-dir", dir.as_str(), "--append-system-prompt", "APPEND-MARK"];
    env.run(&args, &[], Stub::new(vec![text_usage("A1", 168_000, 1)]));
    let args = ["-p", "second-turn-question", "--session-id", SESSION, "--bare", "--add-dir", dir.as_str(), "--append-system-prompt", "APPEND-MARK"];
    let run = env.run(&args, &[], Stub::new(vec![text("<summary>S</summary>"), text("A2")]));
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 2, "summary and main");
    for req in &run.requests {
        let system = req["system"].to_string();
        assert_bare_segment_order(&system);
        assert!(!system.contains(OLD), "project AGENTS.md must not be loaded in bare mode");
    }
}

#[test]
fn bare_mid_turn_compaction_reloads_add_dir_in_the_same_process() {
    // 同一行程：工具結果後壓縮，摘要請求時改寫 add-dir 的指示檔；之後的主請求用新內容（裁決 12）。
    let env = Env::new();
    let add_dir = tempfile::tempdir().unwrap();
    let agents = add_dir.path().join("AGENTS.md");
    std::fs::write(&agents, "ADDDIR-MARK\n").unwrap();
    std::fs::write(env.project.path().join("notes.txt"), "notes").unwrap();
    let path = env.project.path().join("notes.txt").to_string_lossy().into_owned();
    let dir = add_dir.path().to_string_lossy().into_owned();
    let stub = Stub {
        script: vec![read_call(&path, 168_000), text("<summary>S</summary>"), read_call(&path, 1), text("done")],
        window: Some(200_000),
        hook: Some((2, Box::new(move || std::fs::write(&agents, "ADDDIR-NEW\n").unwrap()))),
    };
    let args = ["-p", "go", "--session-id", SESSION, "--bare", "--add-dir", dir.as_str(), "--append-system-prompt", "APPEND-MARK", "--permission-prompts", "auto", "--tools", "default"];
    let run = env.run(&args, &[], stub);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 4, "main, summary, main, main");
    assert!(run.requests[0]["system"].to_string().contains("ADDDIR-MARK"), "first request uses the file at start");
    for req in &run.requests[2..] {
        let system = req["system"].to_string();
        assert!(system.contains("ADDDIR-NEW") && !system.contains("ADDDIR-MARK"), "after compaction the add-dir file is re-read");
        assert!(!system.contains(OLD), "project AGENTS.md never loaded in bare mode");
    }
}
