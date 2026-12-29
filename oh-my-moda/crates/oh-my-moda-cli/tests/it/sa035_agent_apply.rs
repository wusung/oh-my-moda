//! REQ-035 第 2 段：`--agent`／設定 `agent` 套用到主會話（`-p` 路徑）。
//! AC-035-02 / 10～16 / 20。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME／settings，不碰真實端點或金鑰。
//! 請求順序視每個測試而定；GET（`/v1/models`）回 404 且不佔腳本。

use crate::sa351_support::{server, Sandbox};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// 共用定義 A（與 sa035_agents.rs 相同；model = "moda"）。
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

/// 依序回覆 `script`，GET `/v1/models` 回 JSON 模型清單，POST 回 JSON body。
fn start_stub_with_models(script: Vec<Value>, models: Vec<&str>) -> (u16, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&requests);
    let models_json = serde_json::to_string(&json!({"data": models.iter().map(|m| json!({"id": m})).collect::<Vec<_>>()})).unwrap();
    std::thread::spawn(move || {
        let mut script = script.into_iter();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (status, body) = match read_request(&mut stream) {
                Some(req) => {
                    sink.lock().unwrap().push(req);
                    ("200 OK", script.next().unwrap_or_else(|| text("(script exhausted)")).to_string())
                }
                None => ("200 OK", models_json.clone()),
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

/// 初始化事件（system/init）解析自 stdout 第一行。
fn init_event(stdout: &str) -> Value {
    stdout
        .lines()
        .find(|l| l.trim_start().starts_with("{"))
        .and_then(|l| serde_json::from_str::<Value>(l).ok())
        .expect("init event not found in stdout: {stdout}")
}

/// 回傳請求的工具名稱清單（排序後）。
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

/// 回傳請求的 messages 陣列。
fn messages(request: &Value) -> Vec<Value> {
    request["messages"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

struct Run {
    requests: Vec<Value>,
    stderr: String,
    stdout: String,
    success: bool,
}

/// 執行 `ommd -p go --output-format stream-json`；settings 為空物件，模型為 `moda`。
fn ommd_p(args: &[&str], script: Vec<Value>, work: &TempDir) -> Run {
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
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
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

/// 執行 `ommd -p go --output-format stream-json`，並以給定 settings 內容寫入 settings.json。
fn ommd_p_with_settings(args: &[&str], settings_json: &Value, script: Vec<Value>, work: &TempDir) -> Run {
    let home = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, settings_json.to_string()).unwrap();
    let (port, requests) = start_stub(script);
    let out = Command::new(BIN)
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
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

/// AC-035-02：`--agents "$A" --agent reviewer` → exit 0；第一個模型請求 model 為 M、
/// tools 恰為 Read/Grep、系統提示含 SENTINEL-R 且不含 ommd 預設開頭句；init model 為 M。
#[test]
fn ac035_02_p_applies_agent() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents", A, "--agent", "reviewer"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "應送出模型請求，stderr: {}", run.stderr);

    let init = init_event(&run.stdout);
    assert_eq!(init["model"], json!("moda"), "init model: {init:#?}, stderr: {}", run.stderr);

    let req = &run.requests[0];
    assert_eq!(req["model"], json!("moda"), "request model: {req:#?}, stderr: {}", run.stderr);
    assert_eq!(
        tool_names(req),
        vec!["grep", "read"],
        "request tools: {req:#?}, stderr: {}",
        run.stderr
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.contains("SENTINEL-R"),
        "system 缺 SENTINEL-R: {system}, stderr: {}",
        run.stderr
    );
    assert!(
        !system.contains("You are ommd"),
        "system 不應含 ommd 預設提示: {system}, stderr: {}",
        run.stderr
    );
}

/// AC-035-10：`--agent nosuch` → exit 1，stderr 含 `--agent 'nosuch' not found. Available agents:`
///；假 API 沒收到請求。
#[test]
fn ac035_10_agent_not_found_exits_one() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agent", "nosuch"],
        vec![],
        &work,
    );
    assert!(!run.success, "stderr: {}", run.stderr);
    assert!(
        run.stderr.contains("--agent 'nosuch' not found. Available agents:"),
        "stderr: {}",
        run.stderr
    );
    assert_eq!(run.requests.len(), 0, "不得送出請求，stderr: {}", run.stderr);
}

/// AC-035-11：專案設定 `{"agent":"reviewer"}` ＋ `--agents "$A"` → 結果同 AC-035-02。
#[test]
fn ac035_11_settings_agent() {
    let work = TempDir::new().expect("work dir");
    let settings = json!({"agent": "reviewer"});
    let run = ommd_p_with_settings(
        &["-p", "go", "--output-format", "stream-json", "--agents", A],
        &settings,
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let req = &run.requests[0];
    assert_eq!(req["model"], json!("moda"), "request model: {req:#?}, stderr: {}", run.stderr);
    assert_eq!(
        tool_names(req),
        vec!["grep", "read"],
        "request tools: {req:#?}, stderr: {}",
        run.stderr
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.contains("SENTINEL-R"),
        "system 缺 SENTINEL-R: {system}, stderr: {}",
        run.stderr
    );
}

/// AC-035-12：專案設定 `{"agent":"nosuch"}` → exit 0，stderr 無 agent 相關訊息，
/// 模型請求為一般會話。
#[test]
fn ac035_12_settings_agent_missing_silent() {
    let work = TempDir::new().expect("work dir");
    let settings = json!({"agent": "nosuch"});
    let run = ommd_p_with_settings(
        &["-p", "go", "--output-format", "stream-json"],
        &settings,
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.stderr.contains("agent"), "stderr 不應含 agent 訊息: {}", run.stderr);
    assert_eq!(run.requests.len(), 1, "應送出一般會話請求，stderr: {}", run.stderr);
}

/// AC-035-13：空 prompt → 系統提示與不加參數時相同；tools 只有 Read。
#[test]
fn ac035_13_empty_prompt() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"{"e":{"description":"d","prompt":"","tools":["Read"]}}"#,
            "--agent",
            "e",
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let req = &run.requests[0];
    assert_eq!(
        tool_names(req),
        vec!["read"],
        "request tools: {req:#?}, stderr: {}",
        run.stderr
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        !system.contains("You are running as agent type"),
        "空 prompt 不得加代理區塊: {system}, stderr: {}",
        run.stderr
    );
}

/// AC-035-14：`initialPrompt` 前置於使用者 prompt，中間空一行。
#[test]
fn ac035_14_initial_prompt() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"{"i":{"description":"d","prompt":"IP","initialPrompt":"INITIAL-XYZ"}}"#,
            "--agent",
            "i",
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let msgs = messages(&run.requests[0]);
    let last = msgs.last().expect("應有訊息");
    assert_eq!(last["role"], "user", "最後一則應為 user: {last:#?}");
    // content 為區塊陣列（正常格式），讀第一個 text 區塊。
    assert_eq!(
        last["content"][0]["text"],
        json!("INITIAL-XYZ\n\ngo"),
        "initialPrompt 前置內容: {last:#?}, stderr: {}",
        run.stderr
    );
}

/// AC-035-15：`disallowedTools` 從預設工具移除，其餘預設工具都在。
#[test]
fn ac035_15_disallowed_tools() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"{"d":{"description":"d","prompt":"P","disallowedTools":["Bash","Write"]}}"#,
            "--agent",
            "d",
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let names = tool_names(&run.requests[0]);
    assert!(!names.contains(&"bash".to_string()), "tools: {names:?}");
    assert!(!names.contains(&"write".to_string()), "tools: {names:?}");
    assert!(
        names.iter().any(|n| n == "read"),
        "read 應仍在 tools: {names:?}"
    );
}

/// AC-035-16：`--agents` 覆寫同名內建代理，系統提示含 OVERRIDE-P。
#[test]
fn ac035_16_override_builtin_agent() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &[
            "-p",
            "go",
            "--output-format",
            "stream-json",
            "--agents",
            r#"{"default":{"description":"d","prompt":"OVERRIDE-P"}}"#,
            "--agent",
            "default",
        ],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let system = run.requests[0]["system"].as_str().unwrap_or("");
    assert!(
        system.contains("OVERRIDE-P"),
        "system 缺 OVERRIDE-P: {system}, stderr: {}",
        run.stderr
    );
}

/// AC-035-20：未選代理 → 系統提示不含 `You are running as agent type`。
#[test]
fn ac035_20_no_agent_no_agent_block() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let system = run.requests[0]["system"].as_str().unwrap_or("");
    assert!(
        !system.contains("You are running as agent type"),
        "未選代理不得加代理區塊: {system}, stderr: {}",
        run.stderr
    );
}

/// AC-035-02（擴充，lead 點 14）：代理 `model` 與預設模型不同，驗證 init 與請求兩處均為代理模型。
#[test]
fn ac035_02_agent_model_differs() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"opus"}}"#,
          "--agent", "reviewer"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);

    let init = init_event(&run.stdout);
    assert_eq!(init["model"], json!("opus"), "init model: {init:#?}, stderr: {}", run.stderr);

    let req = &run.requests[0];
    assert_eq!(req["model"], json!("opus"), "request model: {req:#?}, stderr: {}", run.stderr);
}

/// OQ-2：代理 `model` 為 `inherit` 時沿用主會話模型（不覆寫 agent.model）。
#[test]
fn oq2_inherit_uses_session_model() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"inherit"}}"#,
          "--agent", "reviewer"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);

    let init = init_event(&run.stdout);
    assert_eq!(init["model"], json!("moda"), "init model should be session default: {init:#?}, stderr: {}", run.stderr);

    let req = &run.requests[0];
    assert_eq!(req["model"], json!("moda"), "request model should be session default: {req:#?}, stderr: {}", run.stderr);
}

/// OQ-2：代理 `model` 對不到端點模型時 exit 1，stderr 列出可用模型，不送 POST 請求。
#[test]
fn oq2_model_not_found_exits_one() {
    let work = TempDir::new().expect("work dir");
    let (port, requests) = start_stub_with_models(vec![], vec!["claude-opus-5", "claude-sonnet-5"]);
    let out = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read"],"model":"nonexistent-model"}}"#,
          "--agent", "reviewer"])
        .env("HOME", work.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(!out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "exit code should be 1: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(stderr.contains("ommd: model 'nonexistent-model' is not available at this endpoint. Available models:"), "stderr: {stderr}");
    assert!(stderr.contains("claude-opus-5"), "stderr: {stderr}");
    assert!(stderr.contains("claude-sonnet-5"), "stderr: {stderr}");
    let reqs = requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 0, "no POST requests should be sent: {reqs:?}");
}

/// OQ-2：代理 `model` 為別名（opus）時解析為環境變數對應的模型，請求 model 為 claude-opus-5。
#[test]
fn oq2_model_alias_resolved() {
    let work = TempDir::new().expect("work dir");
    let (port, requests) = start_stub_with_models(vec![text("ok")], vec!["claude-opus-5", "claude-sonnet-5"]);
    let out = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read"],"model":"opus"}}"#,
          "--agent", "reviewer"])
        .env("HOME", work.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_DEFAULT_OPUS_MODEL", "claude-opus-5")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let reqs = requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 1, "should send one request: {reqs:?}");
    assert_eq!(reqs[0]["model"], json!("claude-opus-5"), "request model should be claude-opus-5: {reqs:?}");
}

/// 同 `ommd_p`，但 `/v1/models` 回傳 `models`（需要模型清單的測試用）。
fn ommd_p_with_models(args: &[&str], script: Vec<Value>, models: Vec<&str>, work: &TempDir) -> Run {
    let home = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();
    let (port, requests) = start_stub_with_models(script, models);
    let out = Command::new(BIN)
        .args(args)
        .env("HOME", home.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let requests = requests.lock().unwrap().clone();
    Run { requests, stderr, stdout, success: out.status.success() }
}

/// 系統提示中每個會話不同的 Scratchpad 路徑（`Scratchpad: <路徑>` 行）換成固定字串，其餘內容不動。
fn without_scratchpad_path(system: &str) -> String {
    system
        .lines()
        .map(|l| if l.starts_with("Scratchpad: ") { "Scratchpad: <SCRATCHPAD>".to_string() } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n")
}

/// D.11：內建代理端對端。`--agent plan`（is_builtin=true，tools 空＝不限制）：
/// 系統提示與未給 `--agent` 時相同（不取代），工具全部可用。
#[test]
fn d11_builtin_agent_plan_no_system_prompt_replace() {
    let work = TempDir::new().expect("work dir");
    // `--agent plan`：內建代理不取代系統提示，工具不限制。
    let run_agent = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agent", "plan"],
        vec![text("ok")],
        &work,
    );
    assert!(run_agent.success, "stderr: {}", run_agent.stderr);
    let system_agent = run_agent.requests[0]["system"].as_str().unwrap_or("");
    assert!(
        !system_agent.contains("You are a software architect"),
        "內建代理不應取代系統提示: {system_agent}, stderr: {}",
        run_agent.stderr
    );
    let tools_agent = tool_names(&run_agent.requests[0]);
    assert!(
        tools_agent.iter().any(|n| n == "read"),
        "read 應仍在 tools: {tools_agent:?}"
    );
    assert!(
        tools_agent.iter().any(|n| n == "bash"),
        "bash 應仍在 tools: {tools_agent:?}"
    );

    // 未給 `--agent`：系統提示應相同，工具亦全部可用。
    let run_none = ommd_p(
        &["-p", "go", "--output-format", "stream-json"],
        vec![text("ok")],
        &work,
    );
    assert!(run_none.success, "stderr: {}", run_none.stderr);
    let system_none = run_none.requests[0]["system"].as_str().unwrap_or("");
    // 只有每個會話不同的 Scratchpad 路徑可以不同，其餘必須完全相同。
    assert_eq!(
        without_scratchpad_path(system_agent),
        without_scratchpad_path(system_none),
        "內建代理的系統提示應與未給 --agent 時相同: {system_agent} vs {system_none}"
    );
    let tools_none = tool_names(&run_none.requests[0]);
    assert_eq!(tools_agent, tools_none, "工具清單應相同: {tools_agent:?} vs {tools_none:?}");
}

/// D.13：系統提示以代理 `prompt` 開頭（不含前綴），不可只用 `contains`。
#[test]
fn d13_system_prompt_starts_with_agent_prompt() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"s":{"description":"d","prompt":"SYSTEM-PROMPT-START","tools":["Read"]}}"#,
          "--agent", "s"],
        vec![text("ok")],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);
    let system = run.requests[0]["system"].as_str().unwrap_or("");
    assert!(
        system.starts_with("SYSTEM-PROMPT-START"),
        "system 應以代理 prompt 開頭: {system}, stderr: {}",
        run.stderr
    );
}

/// OQ-3：`--model` 與代理 `model` 並存，請求的 `model` 是 `--model` 的值，系統提示仍含代理提示。
#[test]
fn oq3_cli_model_wins_over_agent_model() {
    let work = TempDir::new().expect("work dir");
    // 端點提供 claude-sonnet-5（--model）與 claude-opus-5（代理 model），請求應用 --model 的值。
    let run = ommd_p_with_models(
        &["-p", "go", "--output-format", "stream-json", "--model", "claude-sonnet-5",
          "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
          "--agent", "reviewer"],
        vec![text("ok")],
        vec!["claude-sonnet-5", "claude-opus-5"],
        &work,
    );
    assert!(run.success, "stderr: {}", run.stderr);
    assert!(!run.requests.is_empty(), "stderr: {}", run.stderr);

    let req = &run.requests[0];
    assert_eq!(req["model"], json!("claude-sonnet-5"), "request model should be --model value: {req:#?}, stderr: {}", run.stderr);
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.contains("REVIEW-P"),
        "system 應含代理提示: {system}, stderr: {}",
        run.stderr
    );
}

/// OQ-6 原代理仍可用：第一次給 `--agents A --agent reviewer` 建立會話並持續代理；
/// 第二次 `--session-id X --agents A`（不給 `--agent`）自動沿用 reviewer，無警告。
#[test]
fn oq6_resume_agent_still_available() {
    let home = tempfile::tempdir().expect("home dir");
    let sessions = tempfile::tempdir().expect("sessions dir");
    let work = TempDir::new().expect("work dir");
    let session_id = "11111111-1111-1111-1111-111111111111";

    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();

    let script1 = vec![text("ok")];
    let (port1, requests1) = start_stub(script1);
    let out1 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", A, "--agent", "reviewer"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port1}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out1.status.success(), "第一次 stderr: {}", String::from_utf8_lossy(&out1.stderr));

    // 第二次：續接同一會話，不給 --agent，應自動沿用 reviewer。
    let script2 = vec![text("ok")];
    let (port2, requests2) = start_stub(script2);
    let out2 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", A])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out2.status.success(), "第二次 stderr: {}", String::from_utf8_lossy(&out2.stderr));
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(!stderr2.contains("no longer available"), "不應印代理不可用警告: {stderr2}");

    let reqs2 = requests2.lock().unwrap().clone();
    assert!(!reqs2.is_empty(), "應送出模型請求");
    let req = &reqs2[0];
    assert_eq!(req["model"], json!("moda"), "請求 model 應為 session model: {req:#?}");
    assert_eq!(
        tool_names(req),
        vec!["grep", "read"],
        "請求 tools 應為 reviewer 的 Read/Grep: {req:#?}"
    );
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.contains("SENTINEL-R"),
        "system 應含 reviewer 的提示: {system}"
    );
}

/// OQ-6 原代理不在了：第一次建立會話並持續 reviewer；第二次不給 --agents（reviewer 未註冊），
/// exit 0，stderr 印「This session was running agent...」，工具退回預設，model 與 system prompt 沿用。
#[test]
fn oq6_resume_agent_no_longer_available() {
    let home = tempfile::tempdir().expect("home dir");
    let sessions = tempfile::tempdir().expect("sessions dir");
    let work = TempDir::new().expect("work dir");
    let session_id = "22222222-2222-2222-2222-222222222222";

    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();

    // 代理 model 與會話 model（OMMD_MODEL=moda）不同，才分得出第二次請求用的是哪一個。
    let agents = r#"{"reviewer":{"description":"Reviews code","prompt":"You are a code reviewer SENTINEL-R","tools":["Read","Grep"],"model":"claude-opus-5"}}"#;

    // 第一次：建立會話，代理 reviewer（model claude-opus-5）。
    let script1 = vec![text("ok")];
    let (port1, _requests1) = start_stub_with_models(script1, vec!["claude-opus-5", "moda"]);
    let out1 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", agents, "--agent", "reviewer"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port1}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out1.status.success(), "第一次 stderr: {}", String::from_utf8_lossy(&out1.stderr));

    // 第二次：不給 --agents（reviewer 未註冊），應 exit 0 並印警告。
    let script2 = vec![text("ok")];
    let (port2, requests2) = start_stub_with_models(script2, vec!["claude-opus-5", "moda"]);
    let out2 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out2.status.success(), "第二次應 exit 0: {}", String::from_utf8_lossy(&out2.stderr));
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        stderr2.contains("This session was running agent 'reviewer', which is no longer available"),
        "應印代理不可用警告: {stderr2}"
    );

    let reqs2 = requests2.lock().unwrap().clone();
    assert!(!reqs2.is_empty(), "應送出模型請求");
    let req = &reqs2[0];
    assert_eq!(req["model"], json!("claude-opus-5"), "model 應沿用會話的 claude-opus-5（非 OMMD_MODEL moda）: {req:#?}");
    // 工具退回預設（不含 reviewer 的 Read/Grep 限制）。
    let names = tool_names(req);
    assert!(
        names.iter().any(|n| n == "bash"),
        "bash 應仍在預設工具: {names:?}"
    );
    // OQ-6 point 14：第二次請求的 system 以原代理的 prompt 開頭。
    let system = req["system"].as_str().unwrap_or("");
    assert!(
        system.starts_with("You are a code reviewer SENTINEL-R"),
        "system 應以原代理 prompt 開頭: {system}"
    );
}

/// OQ-6 行內 --agents 無效：續接時行內 `--agents` 壞 JSON 視為沒給、exit 0。
#[test]
fn oq6_resume_inline_agents_invalid_exit_zero() {
    let home = tempfile::tempdir().expect("home dir");
    let sessions = tempfile::tempdir().expect("sessions dir");
    let work = TempDir::new().expect("work dir");
    let session_id = "33333333-3333-3333-3333-333333333333";

    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();

    // 第一次：建立會話，無代理。
    let script1 = vec![text("ok")];
    let (port1, _requests1) = start_stub(script1);
    let out1 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port1}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out1.status.success(), "第一次 stderr: {}", String::from_utf8_lossy(&out1.stderr));

    // 第二次：行內 --agents 壞 JSON，續接時視為沒給、exit 0。
    let script2 = vec![text("ok")];
    let (port2, _requests2) = start_stub(script2);
    let out2 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", "{bad json}"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out2.status.success(), "壞 inline --agents 續接應 exit 0: {}", String::from_utf8_lossy(&out2.stderr));
}

/// OQ-6 --agents 檔案無效：續接時 --agents-file 指向的檔案無效，exit 1，不送請求。
#[test]
fn oq6_resume_agents_file_invalid_exit_one() {
    let home = tempfile::tempdir().expect("home dir");
    let sessions = tempfile::tempdir().expect("sessions dir");
    let work = TempDir::new().expect("work dir");
    let session_id = "44444444-4444-4444-4444-444444444444";

    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();
    let agents_file = home.path().join("agents.json");
    std::fs::write(&agents_file, "{not valid json}").unwrap();

    // 第一次：建立會話，無代理。
    let script1 = vec![text("ok")];
    let (port1, _requests1) = start_stub(script1);
    let out1 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port1}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out1.status.success(), "第一次 stderr: {}", String::from_utf8_lossy(&out1.stderr));

    // 第二次：--agents-file 指向無效檔案，exit 1，不送請求。
    let (port2, requests2) = start_stub(vec![]);
    let out2 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", agents_file.to_str().unwrap(), "--agents-file"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(!out2.status.success(), "無效 --agents-file 應 exit 1: {}", String::from_utf8_lossy(&out2.stderr));
    assert_eq!(out2.status.code(), Some(1), "exit code should be 1: {}", String::from_utf8_lossy(&out2.stderr));
    let reqs2 = requests2.lock().unwrap().clone();
    assert_eq!(reqs2.len(), 0, "不應送出請求: {reqs2:?}");
}

/// 設定層 `agent` 覆蓋順序：user → project → local（C.13）。
/// 不給 `--agent`／`--settings`／`OMMD_SETTINGS_FILE`；依序加入三層檔案，每加一層跑一次。
#[test]
fn config_layer_agent_override_order() {
    let sb = Sandbox::new(&[], &[]);
    let defs = r#"{"u":{"description":"d","prompt":"USER-P"},"p":{"description":"d","prompt":"PROJECT-P"},"l":{"description":"d","prompt":"LOCAL-P"}}"#;

    // 步驟 1：user 層（<HOME>/.ommd/settings.json）→ USER-P。
    std::fs::write(sb.path("home/.ommd/settings.json"), json!({"agent": "u"}).to_string()).unwrap();
    sb.print(&["--agents", defs]);
    assert!(sb.systems().last().unwrap().starts_with("USER-P"), "只有 user 層: {:?}", sb.systems());

    // 步驟 2：加入 project 層（./.claude/settings.json）→ PROJECT-P。
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    std::fs::write(sb.path("proj/.claude/settings.json"), json!({"agent": "p"}).to_string()).unwrap();
    sb.print(&["--agents", defs]);
    assert!(sb.systems().last().unwrap().starts_with("PROJECT-P"), "user＋project 層: {:?}", sb.systems());

    // 步驟 3：加入 local 層（./.claude/settings.local.json）→ LOCAL-P。
    std::fs::write(sb.path("proj/.claude/settings.local.json"), json!({"agent": "l"}).to_string()).unwrap();
    sb.print(&["--agents", defs]);
    assert!(sb.systems().last().unwrap().starts_with("LOCAL-P"), "三層齊備: {:?}", sb.systems());
    assert_eq!(sb.systems().len(), 3, "三次執行各一個請求");
}

/// C：全新會話、行內 `--agents` 無效 → exit 1、沒有請求。
#[test]
fn c_new_session_inline_agents_invalid_exit_one() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents", "{bad json}"],
        vec![],
        &work,
    );
    assert!(!run.success, "壞 inline --agents 全新會話應 exit 1: {}", run.stderr);
    assert_eq!(run.requests.len(), 0, "不應送出請求: {}", run.stderr);
}

/// C：全新會話有 `initialPrompt` → 送出；接回同一會話 → 不再送。
#[test]
fn c_initial_prompt_sent_once() {
    let home = tempfile::tempdir().expect("home dir");
    let sessions = tempfile::tempdir().expect("sessions dir");
    let work = TempDir::new().expect("work dir");
    let session_id = "55555555-5555-5555-5555-555555555555";

    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, json!({}).to_string()).unwrap();

    // 第一次：全新會話，有 initialPrompt。
    let script1 = vec![text("ok")];
    let (port1, requests1) = start_stub(script1);
    let out1 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", r#"{"ip":{"description":"d","prompt":"P","initialPrompt":"INITIAL-IP"}}"#,
          "--agent", "ip"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port1}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out1.status.success(), "第一次 stderr: {}", String::from_utf8_lossy(&out1.stderr));
    let reqs1 = requests1.lock().unwrap().clone();
    assert!(!reqs1.is_empty(), "第一次應送出請求");
    let msgs1 = reqs1[0]["messages"].as_array().expect("messages 陣列");
    let last1 = msgs1.last().expect("應有訊息");
    assert_eq!(last1["content"][0]["text"], json!("INITIAL-IP\n\nhello"), "第一次應前置 initialPrompt: {last1:#?}");

    // 第二次：接回同一會話，不再送 initialPrompt。
    let script2 = vec![text("ok")];
    let (port2, requests2) = start_stub(script2);
    let out2 = Command::new(BIN)
        .args(&["-p", "hello", "--output-format", "stream-json", "--session-id", session_id,
          "--agents", r#"{"ip":{"description":"d","prompt":"P","initialPrompt":"INITIAL-IP"}}"#,
          "--agent", "ip"])
        .env("HOME", home.path())
        .env("OMMD_SESSIONS_DIR", sessions.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out2.status.success(), "第二次 stderr: {}", String::from_utf8_lossy(&out2.stderr));
    let reqs2 = requests2.lock().unwrap().clone();
    assert!(!reqs2.is_empty(), "第二次應送出請求");
    let msgs2 = reqs2[0]["messages"].as_array().expect("messages 陣列");
    let last2 = msgs2.last().expect("應有訊息");
    assert_eq!(last2["content"][0]["text"], json!("hello"), "接回時不應前置 initialPrompt: {last2:#?}");
}

/// C：沒設預設模型但代理有 model → 正常執行。
#[test]
fn c_agent_model_without_default() {
    let work = TempDir::new().expect("work dir");
    let (port, requests) = start_stub_with_models(vec![text("ok")], vec!["claude-opus-5"]);
    let out = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
          "--agent", "reviewer"])
        .env("HOME", work.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_MODEL")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let reqs = requests.lock().unwrap().clone();
    assert!(!reqs.is_empty(), "應送出請求");
    assert_eq!(reqs[0]["model"], json!("claude-opus-5"), "model 應為代理的 model: {reqs:?}");
}

/// C：代理 model（claude-opus-5）優先於 `OMMD_MODEL`（claude-sonnet-5）（OQ-3）。
#[test]
fn c_agent_model_overrides_ommd_model() {
    let work = TempDir::new().expect("work dir");
    // 端點同時提供 claude-sonnet-5（預設 via OMMD_MODEL）與 claude-opus-5（代理 model）。
    let (port, requests) = start_stub_with_models(vec![text("ok")], vec!["claude-opus-5", "claude-sonnet-5"]);
    let out = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
          "--agent", "reviewer"])
        .env("HOME", work.path())
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "claude-sonnet-5")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let reqs = requests.lock().unwrap().clone();
    assert!(!reqs.is_empty(), "應送出請求");
    assert_eq!(reqs[0]["model"], json!("claude-opus-5"), "沒給 --model 時應用代理的 claude-opus-5，而非 OMMD_MODEL claude-sonnet-5: {reqs:?}");
}

/// C：代理 `model` 被 managed 設定的 `deniedModels` 擋下 → exit 1、不送請求、可用清單不含該模型。
/// 對照組：同樣代理，managed 檔沒有 `deniedModels` → exit 0，請求 model 為 claude-opus-5。
#[test]
fn c_agent_model_denied_exits_one() {
    let work = TempDir::new().expect("work dir");
    let home = tempfile::tempdir().expect("home dir");
    let agents = r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read"],"model":"claude-opus-5"}}"#;
    // deniedModels 只在 managed 設定生效（OMMD_MANAGED_SETTINGS_FILE）。
    let managed_file = home.path().join("managed.json");
    std::fs::write(&managed_file, json!({"deniedModels":["claude-opus-5"]}).to_string()).unwrap();
    let (port, requests) = start_stub_with_models(vec![], vec!["claude-opus-5", "claude-sonnet-5"]);
    let out = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents", agents, "--agent", "reviewer"])
        .env("HOME", home.path())
        .env("OMMD_MANAGED_SETTINGS_FILE", &managed_file)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(!out.status.success(), "deniedModels 應 exit 1: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "exit code should be 1: {}", String::from_utf8_lossy(&out.stderr));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("ommd: model 'claude-opus-5' is not available at this endpoint. Available models:"), "stderr: {stderr}");
    // Clean 清單應過濾 deniedModels，不含 claude-opus-5。
    let list = stderr.split("Available models:").nth(1).unwrap_or("");
    assert!(list.contains("claude-sonnet-5"), "available list should contain sonnet: {list}");
    assert!(!list.contains("claude-opus-5"), "denied model should not appear in available list: {list}");
    let reqs = requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 0, "不應送出請求: {reqs:?}");

    // 對照組：managed 檔沒有 deniedModels → 同樣代理可執行。
    let empty_managed = home.path().join("managed-empty.json");
    std::fs::write(&empty_managed, json!({}).to_string()).unwrap();
    let (port2, requests2) = start_stub_with_models(vec![text("ok")], vec!["claude-opus-5", "claude-sonnet-5"]);
    let control = Command::new(BIN)
        .args(&["-p", "go", "--output-format", "stream-json", "--agents", agents, "--agent", "reviewer"])
        .env("HOME", home.path())
        .env("OMMD_MANAGED_SETTINGS_FILE", &empty_managed)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port2}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env_remove("OMMD_API_KEY")
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    assert!(control.status.success(), "對照組應 exit 0: {}", String::from_utf8_lossy(&control.stderr));
    let reqs2 = requests2.lock().unwrap().clone();
    assert!(!reqs2.is_empty(), "對照組應送出請求");
    assert_eq!(reqs2[0]["model"], json!("claude-opus-5"), "對照組 model 應為 claude-opus-5: {reqs2:?}");
}

/// C：設定檔 `agent: reviewer`（不給 `--agent`）＋ `--safe-mode` → 不套用代理，exit 0、有請求、system 不含 REVIEW-P；
/// 對照組：同設定、不加 `--safe-mode` → system 以 REVIEW-P 開頭。
#[test]
fn c_safe_mode_does_not_apply_agent() {
    let work = TempDir::new().expect("work dir");
    let agents = r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"]}}"#;
    let settings = json!({"agent": "reviewer"});

    let safe = ommd_p_with_settings(
        &["-p", "go", "--output-format", "stream-json", "--safe-mode", "--agents", agents],
        &settings,
        vec![text("ok")],
        &work,
    );
    assert!(safe.success, "safe mode 應 exit 0: {}", safe.stderr);
    assert!(!safe.requests.is_empty(), "safe mode 應送出請求");
    let system = safe.requests[0]["system"].as_str().unwrap_or("");
    assert!(!system.contains("REVIEW-P"), "safe mode 不應套用代理提示: {system}");

    let control = ommd_p_with_settings(
        &["-p", "go", "--output-format", "stream-json", "--agents", agents],
        &settings,
        vec![text("ok")],
        &work,
    );
    assert!(control.success, "對照組 stderr: {}", control.stderr);
    let system2 = control.requests.first().and_then(|r| r["system"].as_str()).unwrap_or("");
    assert!(system2.starts_with("REVIEW-P"), "對照組 system 應以代理提示開頭: {system2}");
}

/// C：`mcp__` 工具受代理 `tools` 限制（真的 stdio MCP 伺服器 `a`，工具 `mcp__a__echo`）。
/// 有 `tools: ["Read"]` → 沒有任何 `mcp__` 工具；沒有 `tools` → 有 `mcp__a__` 工具。
#[test]
fn c_agent_tools_restrict_mcp() {
    let restricted = Sandbox::new(&[("a", server("Use A."))], &[]);
    restricted.print(&[
        "--agents",
        r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read"]}}"#,
        "--agent",
        "reviewer",
    ]);
    let names = tool_names(&restricted.requests()[0]);
    assert!(!names.iter().any(|n| n.starts_with("mcp__")), "有 tools 時不應有 MCP 工具: {names:?}");

    let unrestricted = Sandbox::new(&[("a", server("Use A."))], &[]);
    unrestricted.print(&[
        "--agents",
        r#"{"reviewer":{"description":"d","prompt":"P"}}"#,
        "--agent",
        "reviewer",
    ]);
    let names2 = tool_names(&unrestricted.requests()[0]);
    assert!(names2.iter().any(|n| n.starts_with("mcp__a__")), "沒有 tools 時應有 mcp__a__ 工具: {names2:?}");
}

/// C：舊格式欄位型別錯誤 → exit 1（例如 `default_isolation` 值不合法）。
#[test]
fn c_old_format_field_type_error_exit_one() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--agents",
          r#"[{"name":"reviewer","description":"d","prompt":"P","default_isolation":123}]"#,
          "--agent", "reviewer"],
        vec![],
        &work,
    );
    assert!(!run.success, "舊格式欄位型別錯誤應 exit 1: {}", run.stderr);
    assert_eq!(run.requests.len(), 0, "不應送出請求: {}", run.stderr);
}

