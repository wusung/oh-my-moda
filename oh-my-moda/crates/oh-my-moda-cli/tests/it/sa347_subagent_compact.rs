//! SA-347（REQ-310 批次 5b）：子代理自動壓縮（`-p` 路徑）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME；不碰真實端點或金鑰。
//! 每個「沒有發生」的斷言都與「會發生」的對照組用同一套 stub。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const SESSION: &str = "5a347b34-7b34-4b34-8b34-000000000349";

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
/// 狀態行依 `__status` 數字對應：400、401、500；其他數字 `panic!`。
fn start_stub(stub: Stub) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stub");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let Stub { script, window } = stub;
    std::thread::spawn(move || {
        let mut replies = script.into_iter();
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
                    let reply = replies.next().unwrap_or_else(|| text("done"));
                    let (status, body) = match reply.get("__status").and_then(Value::as_u64) {
                        Some(400) => ("400 Bad Request", reply["__body"].to_string()),
                        Some(401) => ("401 Unauthorized", reply["__body"].to_string()),
                        Some(500) => ("500 Internal Server Error", reply["__body"].to_string()),
                        Some(code) => panic!("unexpected stub status {code}"),
                        None => ("200 OK", reply.to_string()),
                    };
                    (status, body)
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

fn text(t: &str) -> Value {
    message(json!([{"type": "text", "text": t}]), "end_turn", 1, 1)
}

fn read_call(path: &str, input: u64) -> Value {
    message(json!([{"type": "tool_use", "id": "toolu_r", "name": "read", "input": {"path": path}}]), "tool_use", input, 1)
}

fn agent_call(prompt: &str, subagent_type: &str, input: u64) -> Value {
    message(
        json!([{"type": "tool_use", "id": "toolu_a", "name": "Agent", "input": {"description": "d", "prompt": prompt, "subagent_type": subagent_type}}]),
        "tool_use",
        input,
        1,
    )
}

fn http_error(code: u64, message: &str) -> Value {
    json!({"__status": code, "__body": {"type": "error", "error": {"type": "invalid_request_error", "message": message}}})
}

fn is_summary_request(req: &Value) -> bool {
    req.to_string().contains("<summary>")
}

struct Env {
    home: TempDir,
    project: TempDir,
}

struct Run {
    out: std::process::Output,
    requests: Vec<Value>,
}

impl Env {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        // 子代理讀取的大檔放在各自的 project 目錄，不共用 /tmp。
        std::fs::write(project.path().join("big.txt"), "x".repeat(200_000)).unwrap();
        std::fs::write(project.path().join("AGENTS.md"), "OLD-AGENTS-MARK\n").unwrap();
        Self { home, project }
    }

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

    /// `-p <prompt> --session-id SESSION --permission-prompts auto`，要求 exit 0。
    fn print(&self, prompt: &str, extra: &[&str], extra_env: &[(&str, &str)], script: Vec<Value>) -> Run {
        let mut args = vec!["-p", prompt, "--session-id", SESSION, "--permission-prompts", "auto"];
        args.extend_from_slice(extra);
        self.run(&args, extra_env, Stub::new(script))
    }

    fn session_text(&self) -> String {
        let path = messages_file(self.home.path()).expect("session record");
        std::fs::read_to_string(path).unwrap()
    }
}

fn stdout(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stdout).into_owned()
}

fn stderr(run: &Run) -> String {
    String::from_utf8_lossy(&run.out.stderr).into_owned()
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

/// 主：Agent 工具呼叫（啟動子代理） → 子 read → 子摘要 → 子 SUB-DONE → 主 MAIN-DONE。
/// 請求索引：0 主、1 子（read）、2 子的摘要、3 子的摘要後請求、4 主（收到子代理結果）。
fn script_ac310_23() -> Vec<Value> {
    vec![
        agent_call("SUB-GO", "general-purpose", 100),
        read_call("big.txt", 168_000),
        text("<summary>SUB-SUMMARY</summary>"),
        text("SUB-DONE"),
        text("MAIN-DONE"),
    ]
}

/// 對照：子代理 read 用 166,000（未超門檻），沒有摘要請求。
fn script_under_threshold() -> Vec<Value> {
    vec![
        agent_call("SUB-GO", "general-purpose", 100),
        read_call("big.txt", 166_000),
        text("SUB-DONE"),
        text("MAIN-DONE"),
    ]
}

/// 超限後重送：子代理讀檔後的請求回 400（prompt is too long）→ 摘要 → 重送成功。
/// 先讀檔才有已回答的內容可以摘要；第一次請求就超限時沒有內容可壓縮。
fn script_resend() -> Vec<Value> {
    vec![
        agent_call("SUB-GO", "general-purpose", 100),
        read_call("big.txt", 100),
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("<summary>SUB-SUMMARY</summary>"),
        text("SUB-DONE"),
        text("MAIN-DONE"),
    ]
}

/// 摘要失敗：摘要請求回 400（bad request）→ 子代理以錯誤結束 → 主對話收到錯誤後繼續。
fn script_summary_failure() -> Vec<Value> {
    vec![
        agent_call("SUB-GO", "general-purpose", 100),
        read_call("big.txt", 168_000),
        http_error(400, "bad request"),
        text("MAIN-DONE"),
    ]
}

/// 主對話自己壓縮的對照腳本（用於 stream-json 對照組）。
fn script_main_compacts() -> Vec<Value> {
    vec![
        read_call("big.txt", 168_000),
        text("<summary>MAIN-SUMMARY</summary>"),
        text("MAIN-DONE"),
    ]
}

/// 請求最後一則訊息（主對話收到的工具結果）；不含系統提示與工具說明。
fn last_message(request: &Value) -> String {
    request["messages"].as_array().and_then(|m| m.last()).expect("messages").to_string()
}

#[test]
fn t1_ac310_23_subagent_compacts_own_dialogue() {
    let env = Env::new();
    let run = env.print(
        "main question",
        &[],
        &[],
        script_ac310_23(),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 5, "main, sub read, sub summary, sub resend, main: {:?}", run.requests.len());
    assert!(run.requests[0].to_string().contains("main question"), "request 0 is the main request");
    assert!(run.requests[0].to_string().contains("Agent"), "request 0 is the Agent tool call");
    assert!(is_summary_request(&run.requests[2]), "request 2 is the subagent summary");
    // request 3: 含 SUB-SUMMARY，不含 main question
    let r4 = run.requests[3].to_string();
    assert!(r4.contains("SUB-SUMMARY"), "request 3 should contain SUB-SUMMARY: {r4}");
    assert!(!r4.contains("main question"), "request 3 should not contain main question: {r4}");
    // request 4: 含 main question 與 SUB-DONE，不含 SUB-SUMMARY
    let r5 = run.requests[4].to_string();
    assert!(r5.contains("main question"), "request 4 should contain main question: {r5}");
    assert!(r5.contains("SUB-DONE"), "request 4 should contain SUB-DONE: {r5}");
    assert!(!r5.contains("SUB-SUMMARY"), "request 4 should not contain SUB-SUMMARY: {r5}");
    // stdout
    let out = stdout(&run);
    assert!(out.contains("MAIN-DONE"), "stdout: {out}");
    assert_eq!(run.out.status.code(), Some(0), "exit code: {:?}", run.out.status.code());
    // 主會話紀錄不得含子代理內容
    let sess = env.session_text();
    assert!(!sess.contains("compact_boundary"), "session text: {sess}");
    assert!(!sess.contains("SUB-SUMMARY"), "session text: {sess}");
    let usage_count = sess.matches("\"type\":\"request_usage\"").count();
    assert_eq!(usage_count, 5, "request_usage lines: {usage_count}");
}

#[test]
fn t2_under_threshold_no_summary() {
    let env = Env::new();
    let run = env.print("main question", &[], &[], script_under_threshold());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 4, "no summary request: {:?}", run.requests.len());
    // 沒有任何請求是摘要請求
    assert!(!run.requests.iter().any(|r| is_summary_request(r)), "no summary request at all: {:?}", run.requests.len());
    // requests[2] 同時含 SUB-GO 與 tool_result
    let r = run.requests[2].to_string();
    assert!(r.contains("SUB-GO"), "request 2 should contain SUB-GO: {r}");
    assert!(r.contains("\"tool_result\"") || r.contains("tool_result"), "request 2 should contain tool_result: {r}");
}

#[test]
fn t3_resend_after_subagent_overflow() {
    let env = Env::new();
    let run = env.print("main question", &[], &[], script_resend());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 6, "main, sub read, sub overflow, sub summary, sub resend, main");
    assert!(!is_summary_request(&run.requests[2]), "request 2 is the one that overflows: {:?}", run.requests[2]);
    assert!(is_summary_request(&run.requests[3]), "request 3 is the summary: {:?}", run.requests[3]);
    let resent = run.requests[4].to_string();
    assert!(resent.contains("SUB-SUMMARY"), "request 4 contains SUB-SUMMARY: {resent}");
    assert!(!resent.contains("main question"), "request 4 belongs to the subagent: {resent}");
    let main = run.requests[5].to_string();
    assert!(main.contains("main question") && !main.contains("SUB-SUMMARY"), "request 5 is the main request: {main}");
    assert!(last_message(&run.requests[5]).contains("SUB-DONE"), "the main dialogue receives SUB-DONE: {main}");
    assert!(stdout(&run).contains("MAIN-DONE"), "stdout: {}", stdout(&run));
}

#[test]
fn t4_disable_auto_compact_no_summary() {
    let env = Env::new();
    let script = vec![
        agent_call("SUB-GO", "general-purpose", 100),
        http_error(400, "prompt is too long: 250000 tokens > 200000 maximum"),
        text("MAIN-DONE"),
    ];
    let run = env.print(
        "main question",
        &[],
        &[("DISABLE_AUTO_COMPACT", "1")],
        script,
    );
    assert_eq!(run.out.status.code(), Some(0), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 3, "no summary request with DISABLE_AUTO_COMPACT=1: {:?}", run.requests.len());
    assert!(!run.requests.iter().any(|r| is_summary_request(r)), "no summary request with DISABLE_AUTO_COMPACT=1");
    let r2 = last_message(&run.requests[2]);
    assert!(r2.contains("Prompt is too long"), "request 2 should contain Prompt is too long: {r2}");
    assert!(!r2.contains("/clear"), "request 2 should not contain /clear: {r2}");
    let out = stdout(&run);
    assert!(out.contains("MAIN-DONE"), "stdout: {out}");
}

#[test]
fn t5_summary_failure_reports_error_but_continues() {
    let env = Env::new();
    let run = env.print("main question", &[], &[], script_summary_failure());
    assert_eq!(run.out.status.code(), Some(0), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 4, "main, sub read, sub summary, main");
    assert!(is_summary_request(&run.requests[2]), "request 2 is the failed summary: {:?}", run.requests[2]);
    assert!(run.requests[3].to_string().contains("main question"), "request 3 is the main request");
    let result = last_message(&run.requests[3]);
    assert!(result.contains("automatic compaction failed"), "the main dialogue receives the reason: {result}");
    assert!(stdout(&run).contains("MAIN-DONE"), "stdout: {}", stdout(&run));
}

#[test]
fn t6_stream_json_no_compact_event_for_subagent() {
    let env = Env::new();
    let run = env.print(
        "main question",
        &["--output-format", "stream-json", "--verbose", "--forward-subagent-text"],
        &[],
        script_ac310_23(),
    );
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    let out = stdout(&run);
    assert!(!out.contains("compact_boundary"), "stdout: {out}");
    assert!(!out.contains("\"compacting\""), "stdout: {out}");
    assert!(out.contains("parent_tool_use_id"), "stdout: {out}");
    // 對照：主對話自己壓縮，同樣的旗標 → 有 compact_boundary。
    let env = Env::new();
    let run = env.print(
        "main question",
        &["--output-format", "stream-json", "--verbose", "--forward-subagent-text"],
        &[],
        script_main_compacts(),
    );
    let out = stdout(&run);
    assert!(out.contains("compact_boundary"), "main compacts: {out}");
}

/// 第 7 小項：指示檔範圍。explorer 子代理不帶 AGENTS-MARK；一般類型帶。
#[test]
fn t7_instruction_scope_explorer_without_agents_mark() {
    let env = Env::new();
    let mut script = script_ac310_23();
    script[0] = agent_call("SUB-GO", "explorer", 100);
    let run = env.print("main question", &[], &[], script);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    for i in 1..4 {
        assert!(!run.requests[i].to_string().contains("AGENTS-MARK"), "request {i} should not contain AGENTS-MARK: {:?}", run.requests[i]);
    }
    let env = Env::new();
    let run = env.print("main question", &[], &[], script_ac310_23());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    for i in 1..4 {
        assert!(run.requests[i].to_string().contains("AGENTS-MARK"), "request {i} should contain AGENTS-MARK: {:?}", run.requests[i]);
    }
}

/// 子代理紀錄檔：壓縮後寫入子代理自己的檔案（第 16 點之 1）。
/// `<id>/subagents/` 剛好 1 個檔案，含 SUB-GO、compact_boundary、SUB-SUMMARY、SUB-DONE，
/// 不含 main question；檔案 0600、目錄 0700。
#[test]
fn t8_subagent_writes_own_transcript_file() {
    crate::isolated::isolated!();
    let env = Env::new();
    let run = env.print("main question", &[], &[], script_ac310_23());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    let sub = subagents_dir(&env);
    let files: Vec<_> = fs::read_dir(&sub).unwrap().filter_map(|e| e.ok()).collect();
    assert_eq!(files.len(), 1, "subagents 應剛好 1 個檔案：{files:?}");
    let content = fs::read_to_string(files[0].path()).unwrap();
    assert!(content.contains("SUB-GO"), "子代理對話應含 SUB-GO：{content}");
    assert!(content.contains("compact_boundary"), "應寫入 compact_boundary：{content}");
    assert!(content.contains("SUB-SUMMARY"), "應寫入 SUB-SUMMARY：{content}");
    assert!(content.contains("SUB-DONE"), "應寫入 SUB-DONE：{content}");
    assert!(!content.contains("main question"), "子代理檔不得含主問題：{content}");
    #[cfg(unix)]
    {
        let mode = |p: &std::path::Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        let id_dir = sub.parent().expect("<id> 目錄");
        assert_eq!(mode(&id_dir), 0o700, "<id> 目錄應為 0700");
        assert_eq!(mode(&sub), 0o700, "subagents 目錄應為 0700");
        assert_eq!(mode(&files[0].path()), 0o600, "紀錄檔應為 0600");
    }
}

/// -c 接續同一個會話：新的主請求不得帶入子代理的壓縮對話（第 16 點之 2）。
#[test]
fn t9_resume_does_not_leak_subagent_dialogue() {
    crate::isolated::isolated!();
    let env = Env::new();
    let run1 = env.print("main question", &[], &[], script_ac310_23());
    assert!(run1.out.status.success(), "stderr: {}", stderr(&run1));
    let run2 = env.print("follow up", &["-c"], &[], vec![text("FOLLOW-DONE")]);
    assert!(run2.out.status.success(), "stderr: {}", stderr(&run2));
    assert_eq!(run2.requests.len(), 1, "續寫應只發一則主請求：{:?}", run2.requests.len());
    let r = &run2.requests[0].to_string();
    assert!(r.contains("follow up"), "續寫請求應含新訊息：{r}");
    assert!(!r.contains("SUB-SUMMARY"), "續寫請求不得含子代理摘要：{r}");
    assert_eq!(r.matches("SUB-GO").count(), 1, "歷史中應仍有原本的 Agent 呼叫參數：{r}");
    assert!(r.contains("main question"), "續寫請求應接續原始會話：{r}");
    let out = stdout(&run2);
    assert!(out.contains("FOLLOW-DONE"), "stdout: {out}");
}

/// 巢狀子代理：子代理再呼叫 Agent，兩個子代理共用同一個 subagents 目錄，
/// 沒有第二層 subagents（第 16 點之 3）。
#[test]
fn t10_nested_subagent_same_subagents_dir() {
    crate::isolated::isolated!();
    let env = Env::new();
    let script = vec![
        agent_call("SUB1-GO", "general-purpose", 100),
        agent_call("SUB2-GO", "general-purpose", 100),
        text("SUB2-DONE"),
        text("SUB1-DONE"),
        text("MAIN-DONE"),
    ];
    let run = env.print("main question", &[], &[], script);
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(
        run.requests.len(),
        5,
        "主、子 1、子 2、子 1 接續、主：{:?}",
        run.requests.len()
    );
    assert!(run.requests[0].to_string().contains("main question"));
    assert!(run.requests[1].to_string().contains("SUB1-GO"));
    assert!(run.requests[2].to_string().contains("SUB2-GO"));
    assert!(run.requests[3].to_string().contains("SUB2-DONE"));
    assert!(run.requests[4].to_string().contains("SUB1-DONE"));
    let sub = subagents_dir(&env);
    let files: Vec<_> = fs::read_dir(&sub).unwrap().filter_map(|e| e.ok()).collect();
    assert_eq!(files.len(), 2, "巢狀子代理應產出 2 個紀錄檔：{files:?}");
    for f in &files {
        let name = f.file_name().to_string_lossy().into_owned();
        assert!(name.starts_with("agent-") && name.ends_with(".jsonl"), "{name:?}");
    }
    assert!(!sub.join("subagents").exists(), "不得建立第二層 subagents");
}

/// --no-session-persistence：壓縮照常發生，會話目錄下不得有 agent-*.jsonl（第 16 點之 4）。
#[test]
fn t11_no_session_persistence_no_subagent_files() {
    crate::isolated::isolated!();
    let env = Env::new();
    let run = env.print("main question", &["--no-session-persistence"], &[], script_ac310_23());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert_eq!(run.requests.len(), 5, "無持久化也應壓縮並發 5 則請求：{:?}", run.requests.len());
    assert_eq!(
        count_agent_files(env.home.path()),
        0,
        "不得在會話目錄下寫入 agent-*.jsonl"
    );
}

/// 批次 6：子代理壓縮前執行 `PreCompact` hook，輸入有子代理的欄位。
#[test]
fn t12_pre_compact_hook_gets_the_agent_fields() {
    let env = Env::new();
    let record = env.project.path().join("payload.json");
    fs::create_dir_all(env.project.path().join(".claude")).unwrap();
    let hook = json!({"type": "command", "command": format!("cat > '{}'", record.display())});
    let settings = json!({"hooks": {"PreCompact": [{"hooks": [hook]}]}});
    fs::write(env.project.path().join(".claude/settings.json"), settings.to_string()).unwrap();
    let run = env.print("main question", &[], &[], script_ac310_23());
    assert!(run.out.status.success(), "stderr: {}", stderr(&run));
    assert!(is_summary_request(&run.requests[2]), "子代理照常壓縮");
    let input: Value = serde_json::from_str(&fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!((&input["trigger"], &input["agent_type"]), (&json!("auto"), &json!("general-purpose")));
    assert!(input["agent_id"].as_str().is_some_and(|id| !id.is_empty()), "{input}");
}

fn subagents_dir(env: &Env) -> std::path::PathBuf {
    let record = messages_file(env.home.path()).expect("session record");
    record.with_file_name(SESSION).join("subagents")
}

fn count_agent_files(dir: &std::path::Path) -> u64 {
    let mut count = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let path = e.path();
            if path.is_dir() {
                count += count_agent_files(&path);
            } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("agent-") && name.ends_with(".jsonl") {
                    count += 1;
                }
            }
        }
    }
    count
}
