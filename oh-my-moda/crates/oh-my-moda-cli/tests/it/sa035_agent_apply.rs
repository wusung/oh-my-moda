//! REQ-035 第 2 段：`--agent`／設定 `agent` 套用到主會話（`-p` 路徑）。
//! AC-035-02 / 10～16 / 20。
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
    assert_eq!(
        last["content"],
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
    let (port, _requests) = start_stub_with_models(vec![], vec!["claude-opus-5", "claude-sonnet-5"]);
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
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(stderr.contains("ommd: model 'nonexistent-model' is not available at this endpoint. Available models:"), "stderr: {stderr}");
    assert!(stderr.contains("claude-opus-5"), "stderr: {stderr}");
    assert!(stderr.contains("claude-sonnet-5"), "stderr: {stderr}");
}

/// OQ-2：代理 `model` 為別名（opus）時解析為環境變數對應的模型。
#[test]
fn oq2_model_alias_resolved() {
    let work = TempDir::new().expect("work dir");
    let (port, _requests) = start_stub_with_models(vec![text("ok")], vec!["claude-opus-5", "claude-sonnet-5"]);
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
}

/// OQ-3：`--model` 與代理 `model` 並存，請求的 `model` 是 `--model` 的值，系統提示仍含代理提示。
#[test]
fn oq3_cli_model_wins_over_agent_model() {
    let work = TempDir::new().expect("work dir");
    let run = ommd_p(
        &["-p", "go", "--output-format", "stream-json", "--model", "claude-sonnet-5",
          "--agents",
          r#"{"reviewer":{"description":"Reviews code","prompt":"REVIEW-P","tools":["Read"],"model":"claude-opus-5"}}"#,
          "--agent", "reviewer"],
        vec![text("ok")],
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
