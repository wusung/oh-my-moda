//! D-169：內建 `explorer`、`plan` 不載入 AGENTS.md（REQ-239 FR-239-05；AC-239-04）。
//!
//! 三層指示檔各放一個標記，看 `explorer`、`plan` 的請求是否含標記。
//! 以 `is_builtin` 判斷：使用者自訂同名代理依自訂類型處理（照常載入）。

use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 讀完一個 HTTP 請求；GET 回 None，POST 回 JSON body。
fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
        if buf.starts_with(b"GET ") {
            return None;
        }
        let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
        let len: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
            .unwrap_or(0);
        if buf.len() >= pos + 4 + len {
            return serde_json::from_slice(&buf[pos + 4..]).ok();
        }
    }
    None
}

/// 依序回覆 `script`，記錄每個 POST body；GET（`/v1/models`）回 404 且不佔腳本。
fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (status, body) = match read_request(&mut stream) {
                Some(req) => {
                    sink.lock().unwrap().push(req);
                    ("200 OK", script.next().unwrap_or_else(|| text("(script exhausted)")).to_string())
                }
                None => ("404 Not Found", "{}".to_string()),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (port, requests)
}

fn text(t: &str) -> Value {
    json!({"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":json!([{"type":"text","text":t}]),
        "stop_reason":"end_turn","usage":{"input_tokens":1,"output_tokens":1}})
}

fn tool_use(id: &str, name: &str, input: Value) -> Value {
    json!({"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":json!([{"type":"tool_use","id":id,"name":name,"input":input}]),
        "stop_reason":"tool_use","usage":{"input_tokens":1,"output_tokens":1}})
}

struct Run {
    requests: Vec<Value>,
    stderr: String,
    home: TempDir,
    work: TempDir,
}

/// 三個標記：user AGENTS.md、project AGENTS.md、project .claude/AGENTS.md。
const MARK_USER: &str = "MARK-D169-USER";
const MARK_PROJECT: &str = "MARK-D169-PROJECT";
const MARK_DOTDIR: &str = "MARK-D169-DOTDIR";

fn ommd(args: &[&str], home: &TempDir, work: &TempDir, script: Vec<Value>) -> Run {
    let settings_file = home.path().join("settings.json");
    fs::write(&settings_file, "{}").unwrap();
    let (port, requests) = start_stub(script);
    let out = Command::new(BIN)
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_MANAGED_SETTINGS_FILE")
        .env_remove("OMMD_NONINTERACTIVE")
        .env_remove("OMMD_DEFAULT_OPUS_MODEL")
        .env_remove("OMMD_DEFAULT_SONNET_MODEL")
        .env_remove("OMMD_DEFAULT_HAIKU_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_OPUS_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_SONNET_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_HAIKU_MODEL")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "stderr: {stderr}");
    let requests = requests.lock().unwrap().clone();
    Run { requests, stderr, home: home.clone(), work: work.clone() }
}

/// 主會話請求 + 一個子代理請求（共 2 個 POST）。
fn delegate(home: &TempDir, work: &TempDir, agent_type: &str, def_model: Option<&str>) -> Run {
    let mut custom = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}});
    if let Some(m) = def_model {
        custom["reviewer"]["model"] = json!(m);
    }
    let agents = custom.to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str()],
        home, work,
        vec![
            tool_use(
                "toolu_main",
                "Agent",
                json!({
                    "description": "d",
                    "prompt": "probe",
                    "subagent_type": agent_type,
                    "model": None::<Value>
                }),
            ),
            tool_use("toolu_sub", "bash", json!({"command": "touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    run
}

fn system_of(request: &Value) -> String {
    request["system"].as_str().unwrap_or("").to_string()
}

fn setup_claude_md(home: &TempDir, work: &TempDir) {
    // user AGENTS.md
    fs::create_dir_all(home.path().join(".claude")).unwrap();
    fs::write(home.path().join(".claude").join("AGENTS.md"), MARK_USER).unwrap();
    // project AGENTS.md
    fs::write(work.path().join("AGENTS.md"), MARK_PROJECT).unwrap();
    // project .claude/AGENTS.md
    fs::create_dir_all(work.path().join(".claude")).unwrap();
    fs::write(work.path().join(".claude").join("AGENTS.md"), MARK_DOTDIR).unwrap();
}

/// 7. explorer、plan 的請求不含三個標記；default 與自訂類型含三個；
/// 自訂的同名 explorer 含三個；主會話請求含三個。
#[test]
fn d169_builtin_explorer_plan_skip_claude_md() {
    let home = TempDir::new().unwrap();
    let work = TempDir::new().unwrap();
    setup_claude_md(&home, &work);

    // explorer：內建，不含三個標記
    let run = delegate(&home, &work, "explorer", None);
    let sub_sys = system_of(&run.requests[1]);
    assert!(!sub_sys.contains(MARK_USER), "explorer 不應含 user AGENTS.md：{sub_sys}");
    assert!(!sub_sys.contains(MARK_PROJECT), "explorer 不應含 project AGENTS.md：{sub_sys}");
    assert!(!sub_sys.contains(MARK_DOTDIR), "explorer 不應含 project .claude/AGENTS.md：{sub_sys}");
    // 主會話請求含三個標記
    let main_sys = system_of(&run.requests[0]);
    assert!(main_sys.contains(MARK_USER), "主會話應含 user AGENTS.md：{main_sys}");
    assert!(main_sys.contains(MARK_PROJECT), "主會話應含 project AGENTS.md：{main_sys}");
    assert!(main_sys.contains(MARK_DOTDIR), "主會話應含 project .claude/AGENTS.md：{main_sys}");
}

#[test]
fn d169_builtin_plan_skip_claude_md() {
    let home = TempDir::new().unwrap();
    let work = TempDir::new().unwrap();
    setup_claude_md(&home, &work);

    let run = delegate(&home, &work, "plan", None);
    let sub_sys = system_of(&run.requests[1]);
    assert!(!sub_sys.contains(MARK_USER), "plan 不應含 user AGENTS.md：{sub_sys}");
    assert!(!sub_sys.contains(MARK_PROJECT), "plan 不應含 project AGENTS.md：{sub_sys}");
    assert!(!sub_sys.contains(MARK_DOTDIR), "plan 不應含 project .claude/AGENTS.md：{sub_sys}");
    let main_sys = system_of(&run.requests[0]);
    assert!(main_sys.contains(MARK_USER) && main_sys.contains(MARK_PROJECT) && main_sys.contains(MARK_DOTDIR), "主會話應含三個標記：{main_sys}");
}

#[test]
fn d169_default_and_custom_load_claude_md() {
    let home = TempDir::new().unwrap();
    let work = TempDir::new().unwrap();
    setup_claude_md(&home, &work);

    // default：不含三個標記（內建但非 explorer/plan，照常載入）
    let run = delegate(&home, &work, "default", None);
    let sub_sys = system_of(&run.requests[1]);
    assert!(sub_sys.contains(MARK_USER), "default 應含 user AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_PROJECT), "default 應含 project AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_DOTDIR), "default 應含 project .claude/AGENTS.md：{sub_sys}");

    // 自訂類型（非內建）：照常載入
    let agents = json!({"custom-agent":{"description":"d","prompt":"SENTINEL-R"}}).to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str()],
        &home, &work,
        vec![
            tool_use(
                "toolu_main",
                "Agent",
                json!({
                    "description": "d",
                    "prompt": "probe",
                    "subagent_type": "custom-agent",
                    "model": None::<Value>
                }),
            ),
            tool_use("toolu_sub", "bash", json!({"command": "touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    let sub_sys = system_of(&run.requests[1]);
    assert!(sub_sys.contains(MARK_USER), "自訂類型應含 user AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_PROJECT), "自訂類型應含 project AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_DOTDIR), "自訂類型應含 project .claude/AGENTS.md：{sub_sys}");
}

#[test]
fn d169_custom_same_name_explorer_loads_claude_md() {
    let home = TempDir::new().unwrap();
    let work = TempDir::new().unwrap();
    setup_claude_md(&home, &work);

    // 使用者自訂同名 explorer：非內建，依自訂類型處理（照常載入）
    let agents = json!({"explorer":{"description":"d","prompt":"SENTINEL-CUSTOM"}}).to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str()],
        &home, &work,
        vec![
            tool_use(
                "toolu_main",
                "Agent",
                json!({
                    "description": "d",
                    "prompt": "probe",
                    "subagent_type": "explorer",
                    "model": None::<Value>
                }),
            ),
            tool_use("toolu_sub", "bash", json!({"command": "touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    let sub_sys = system_of(&run.requests[1]);
    assert!(sub_sys.contains(MARK_USER), "自訂同名 explorer 應含 user AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_PROJECT), "自訂同名 explorer 應含 project AGENTS.md：{sub_sys}");
    assert!(sub_sys.contains(MARK_DOTDIR), "自訂同名 explorer 應含 project .claude/AGENTS.md：{sub_sys}");
}
