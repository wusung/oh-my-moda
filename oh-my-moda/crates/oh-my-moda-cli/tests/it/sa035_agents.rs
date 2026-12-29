//! REQ-035 第 1 段：`--agents` 的格式、判讀、驗證與錯誤訊息（AC-035-01、04～09、17～19）。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME／settings，不碰真實端點或金鑰。
//! 請求順序視每個測試而定；GET（`/v1/models`）回 404 且不佔腳本。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// A = REQ-035 AC 指定的共用定義（model 為測試環境可用的模型 id）。
const A: &str = r#"{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"moda"}}"#;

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
            let _ = stream.flush();
        }
    });
    (port, requests)
}

fn message(content: Value, stop: &str) -> Value {
    json!({"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":content,
        "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}})
}

fn text(t: &str) -> Value {
    message(json!([{"type":"text","text":t}]), "end_turn")
}

fn tool_use(id: &str, name: &str, input: Value) -> Value {
    message(json!([{"type":"tool_use","id":id,"name":name,"input":input}]), "tool_use")
}

/// 初始化事件（system/init）解析自 stdout 第一行。
fn init_event(stdout: &str) -> Value {
    stdout
        .lines()
        .find(|l| l.trim_start().starts_with("{"))
        .and_then(|l| serde_json::from_str::<Value>(l).ok())
        .expect("init event not found in stdout: {stdout}")
}

fn tool_names(request: &Value) -> Vec<String> {
    let mut names: Vec<String> = request["tools"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| t["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

struct Run {
    requests: Vec<Value>,
    stderr: String,
    stdout: String,
    success: bool,
}

/// 執行 `ommd`；settings 為空物件，模型為 `moda`，輸出全部捕捉。
fn ommd(args: &[&str], script: Vec<Value>, work: &TempDir) -> Run {
    let home = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();
    let (port, requests) = start_stub(script);
    let out = Command::new(BIN)
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let requests = requests.lock().unwrap().clone();
    Run {
        requests,
        stderr,
        stdout,
        success: out.status.success(),
    }
}

const BUILTIN_AGENTS: &[&str] = &[
    "claude-code-guide",
    "code-review",
    "default",
    "explorer",
    "general-purpose",
    "plan",
];

/// 斷言 init `agents` 為內建清單＋額外的自訂代理（排序後比較）。
fn assert_init_agents(run: &Run, extra: &[&str]) {
    let agents = init_event(&run.stdout)["agents"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut expect: Vec<String> = BUILTIN_AGENTS.iter().map(|s| s.to_string()).collect();
    expect.extend(extra.iter().map(|s| s.to_string()));
    expect.sort();
    let agents: Vec<String> = agents.into_iter().map(|s| s).collect();
    assert_eq!(agents, expect, "init agents: {agents:#?}, stderr: {}", run.stderr);
}

/// AC-035-01：CC 格式行內 JSON，exit 0；init `agents` 含 reviewer；主會話工具不變。
#[test]
fn ac035_01_cc_format_registered_in_init() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(
        &["-p", "go", "--output-format", "stream-json", "--agents", A],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert_init_agents(&run, &["reviewer"]);

    // 主會話工具與不加 --agents 時相同。
    let base = ommd(&["-p", "go", "--output-format", "stream-json"], vec![text("ok")], &work);
    assert!(base.success, "stderr: {}", base.stderr);
    assert_eq!(tool_names(&run.requests[0]), tool_names(&base.requests[0]));
}

/// AC-035-03（檔案可載入、init 含代理）：把 A 寫入 ./agents.json，--agents ./agents.json。
#[test]
fn ac035_03_file_load_init_agents() {
    let work = TempDir::new().expect("work dir");
    std::fs::write(work.path().join("agents.json"), A).unwrap();
    let run = ommd(
        &["-p", "go", "--output-format", "stream-json", "--agents", "./agents.json"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert_init_agents(&run, &["reviewer"]);
}

/// AC-035-04：檔案不存在，exit 1，stderr 含 `Error: --agents file not found:` 與絕對路徑，
/// 假 API 沒收到請求。
#[test]
fn ac035_04_file_not_found() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(&["-p", "go", "--agents", "./nope.json"], vec![], &work);
    assert!(!run.success, "stderr: {}", run.stderr);
    assert!(run.stderr.contains("Error: --agents file not found:"), "stderr: {}", run.stderr);
    assert!(
        run.stderr.split("Error: --agents file not found:").nth(1).unwrap_or_default().contains("nope.json"),
        "stderr: {}",
        run.stderr
    );
    assert_eq!(run.requests.len(), 0, "stderr: {}", run.stderr);
}

/// AC-035-05：無效 JSON，exit 1，第一行 `Error: Invalid --agents configuration:`，
/// 第二行 `invalid JSON:` 開頭；假 API 沒收到請求。
#[test]
fn ac035_05_invalid_json() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(&["-p", "go", "--agents", "{bad"], vec![], &work);
    assert!(!run.success, "stderr: {}", run.stderr);
    // runner 沒有 socat 時 stderr 首行可能是沙箱警告；找到錯誤標題行後再看下一行。
    let mut lines = run.stderr.lines();
    assert!(
        lines.by_ref().any(|l| l == "Error: Invalid --agents configuration:"),
        "stderr: {}",
        run.stderr
    );
    assert!(
        lines.next().map(|l| l.starts_with("invalid JSON:")).unwrap_or(false),
        "stderr: {}",
        run.stderr
    );
    assert_eq!(run.requests.len(), 0, "stderr: {}", run.stderr);
}

/// AC-035-06：schema 錯誤，每個問題一行（`x.description:`、`x.tools:`、`x.prompt:`）。
#[test]
fn ac035_06_schema_errors() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(&["-p", "go", "--agents", r#"{"x":{"prompt":123,"tools":"Read"}}"#], vec![], &work);
    assert!(!run.success, "stderr: {}", run.stderr);
    for needle in ["x.description:", "x.tools:", "x.prompt:"] {
        assert!(run.stderr.contains(needle), "stderr: {}", run.stderr);
    }
    assert_eq!(run.requests.len(), 0, "stderr: {}", run.stderr);
}

/// AC-035-07（OQ-1 過渡期）：舊格式陣列，exit 0，stderr 印一次 deprecation。
#[test]
fn ac035_07_old_format_deprecated() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"[{"name":"demo","description":"d","prompt":"p"}]"#,
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(run.stderr.contains("已棄用") || run.stderr.contains("deprecated"), "stderr: {}", run.stderr);
    // 舊格式照常登記代理：init 含 demo。
    assert_init_agents(&run, &["demo"]);
}

/// AC-035-08：代理名以 `-` 開頭，exit 1，`-x: agent names must not start with '-'`。
#[test]
fn ac035_08_name_starting_with_dash() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(&["-p", "go", "--agents", r#"{"-x":{"description":"d","prompt":"p"}}"#], vec![], &work);
    assert!(!run.success, "stderr: {}", run.stderr);
    assert!(run.stderr.contains("-x: agent names must not start with '-'"), "stderr: {}", run.stderr);
    assert_eq!(run.requests.len(), 0, "stderr: {}", run.stderr);
}

/// AC-035-09：不認得的欄位（`color`、`bogus`）靜默忽略，exit 0，代理照常套用。
#[test]
fn ac035_09_unknown_fields_ignored() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"{"r":{"description":"d","prompt":"p","color":"red","bogus":1}}"#,
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert_init_agents(&run, &["r"]);
}

/// FR-035-08 / OQ-1：`--agents-file` 非 CC 選項，過渡期保留並印 deprecation。
#[test]
fn ac035_flag_agents_file_deprecated() {
    let work = TempDir::new().expect("work dir");
    std::fs::write(work.path().join("agents.json"), A).unwrap();
    let run = ommd(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents-file",
            "--agents",
            "./agents.json",
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(run.stderr.contains("已棄用") || run.stderr.contains("deprecated"), "stderr: {}", run.stderr);
    assert_init_agents(&run, &["reviewer"]);
}

/// AC-035-17：子代理使用定義的 model／tools／prompt；主會話工具不變。
#[test]
fn ac035_17_subagent_uses_definition() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(
        &["-p", "go", "--agents", A],
        vec![
            tool_use("toolu_main", "Agent", json!({"description":"d","prompt":"probe","subagent_type":"reviewer"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert_eq!(run.requests.len(), 3, "stderr: {}", run.stderr);
    assert_eq!(run.requests[1]["model"], json!("moda"), "stderr: {}", run.stderr);
    assert_eq!(tool_names(&run.requests[1]), ["grep", "read"], "stderr: {}", run.stderr);
    assert!(
        run.requests[1]["system"].to_string().contains("SENTINEL-R"),
        "stderr: {}",
        run.stderr
    );
    assert_eq!(
        tool_names(&run.requests[0]),
        tool_names(&run.requests[2]),
        "主會話工具清單不得改變，stderr: {}",
        run.stderr
    );
}

/// AC-035-18：互動模式拒絕檔案路徑，非零結束，stderr 含 t27 訊息。
#[test]
fn ac035_18_interactive_file_rejected() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(&["--trust-workspace", "--agents", "./agents.json", "go"], vec![], &work);
    assert!(!run.success, "stderr: {}", run.stderr);
    assert!(
        run.stderr.contains("--agents takes a JSON object, or a file path only with --print (-p)"),
        "stderr: {}",
        run.stderr
    );
    assert_eq!(run.requests.len(), 0, "stderr: {}", run.stderr);
}

/// AC-035-19：`--safe-mode --agents '{bad'` → exit 0，init `agents` 無自訂代理。
#[test]
fn ac035_19_safe_mode_ignores_agents() {
    let work = TempDir::new().expect("work dir");
    let run = ommd(
        &["-p", "go", "--output-format", "stream-json", "--safe-mode", "--agents", "{bad"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    // safe mode 忽略 --agents：init 只有內建代理，無自訂項。
    assert_init_agents(&run, &[]);
    assert_eq!(run.requests.len(), 1, "stderr: {}", run.stderr);
}
