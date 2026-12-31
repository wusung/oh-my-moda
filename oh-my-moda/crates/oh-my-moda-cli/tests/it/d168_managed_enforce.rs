//! D-168：managed 層存在但未設 `enforceAvailableModels` 時，視為 false 並忽略 file 層（AC-175-16）。
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME／settings，不碰真實端點或金鑰。
//! 模型名稱以 stub 收到的請求 `model` 欄位為準。
//!
//! 行為表（FR-175-02、AC-175-16）：
//! - managed 不存在或為 `{}` → 讀 file 層，無忽略警告
//! - managed 至少有一個鍵但沒設 enforce → 視為 false，不讀 file 的 enforce；file 層也有設時恰一條「已忽略」警告
//! - managed 有設 enforce → managed 勝出（沿用舊文字）

use serde_json::{json, Value};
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

struct Run {
    requests: Vec<Value>,
    stderr: String,
}

/// file 層固定 `{"availableModels":["haiku"],"enforceAvailableModels":true}`，不設 OMMD_Model、不帶 `--model`。
/// managed 為 None 時不提供 managed 檔。
fn run_case(managed: Option<Value>) -> Run {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({"availableModels": ["haiku"], "enforceAvailableModels": true}).to_string()).unwrap();
    let managed_env = match &managed {
        Some(v) => {
            let managed_file = home.path().join("managed.json");
            std::fs::write(&managed_file, v.to_string()).unwrap();
            Some(managed_file)
        }
        None => None,
    };
    let agents = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}}).to_string();
    let (port, requests) = start_stub(vec![
        tool_use("toolu_main", "Agent", json!({"description": "d", "prompt": "probe", "subagent_type": "reviewer", "model": None::<Value>})),
        tool_use("toolu_sub", "bash", json!({"command": "touch marker"})),
        text("SUB-DONE"),
        text("MAIN-DONE"),
    ]);
    let mut cmd = Command::new(BIN);
    cmd.args(["-p", "go", "--agents", agents.as_str()])
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_MODEL")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .env_remove("OMMD_NONINTERACTIVE")
        .env_remove("OMMD_DEFAULT_OPUS_MODEL")
        .env_remove("OMMD_DEFAULT_SONNET_MODEL")
        .env_remove("OMMD_DEFAULT_HAIKU_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_OPUS_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_SONNET_MODEL")
        .env_remove("ANTHROPIC_DEFAULT_HAIKU_MODEL")
        .current_dir(work.path())
        .stdin(Stdio::null());
    if let Some(f) = &managed_env {
        cmd.env("OMMD_MANAGED_SETTINGS_FILE", f);
    } else {
        cmd.env_remove("OMMD_MANAGED_SETTINGS_FILE");
    }
    let out = cmd.output().expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "stderr: {stderr}");
    let requests = requests.lock().unwrap().clone();
    Run { requests, stderr }
}

fn model_of(request: &Value) -> String {
    request["model"].as_str().unwrap_or("(missing)").to_string()
}

/// 含 "enforceAvailableModels" 與「已忽略」的警告條數（排除「已改解析」的改道警告）。
fn ignored_warnings(stderr: &str) -> usize {
    stderr.lines().filter(|l| l.contains("enforceAvailableModels") && l.contains("已忽略")).count()
}

/// 第 1 例：managed `{"cleanupPeriodDays":30}`（有鍵、無 enforce）→ 視為 false，送出預設 moda；恰一條忽略警告。
#[test]
fn d168_managed_other_key_ignores_file_enforce_sends_default() {
    let run = run_case(Some(json!({"cleanupPeriodDays": 30})));
    assert_eq!(model_of(&run.requests[0]), "moda", "stderr: {}", run.stderr);
    assert_eq!(ignored_warnings(&run.stderr), 1, "stderr: {}", run.stderr);
    assert!(run.stderr.contains("managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略"), "stderr: {}", run.stderr);
}

/// 第 2 例：managed `{}` → 讀 file，送出 haiku，無忽略警告。
#[test]
fn d168_managed_empty_reads_file_sends_haiku() {
    let run = run_case(Some(json!({})));
    assert_eq!(model_of(&run.requests[0]), "haiku", "stderr: {}", run.stderr);
    assert_eq!(ignored_warnings(&run.stderr), 0, "stderr: {}", run.stderr);
}

/// 第 3 例：沒有 managed 檔 → 讀 file，送出 haiku，無忽略警告。
#[test]
fn d168_no_managed_reads_file_sends_haiku() {
    let run = run_case(None);
    assert_eq!(model_of(&run.requests[0]), "haiku", "stderr: {}", run.stderr);
    assert_eq!(ignored_warnings(&run.stderr), 0, "stderr: {}", run.stderr);
}
