//! SA-425：REQ-175 FR-175-17／18，CLAUDE_CODE_SUBAGENT_MODEL / _FORCE 環境變數。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME／settings，不碰真實端點或金鑰。
//! 模型名稱以 stub 收到的請求 `model` 欄位為準。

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
    work: TempDir,
}

fn ommd(
    args: &[&str],
    settings: Value,
    script: Vec<Value>,
    env_vars: Vec<(&str, &str)>,
    managed: Option<Value>,
) -> Run {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, settings.to_string()).unwrap();
    let managed_env = match managed {
        Some(v) => {
            let managed_file = home.path().join("managed.json");
            std::fs::write(&managed_file, v.to_string()).unwrap();
            Some(managed_file)
        }
        None => None,
    };
    let (port, requests) = start_stub(script);
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env("HOME", home.path())
        .env("OMMD_MEMORY_DIR", home.path().join("memory"))
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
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
    for (k, v) in &env_vars {
        cmd.env(k, v);
    }
    if let Some(f) = &managed_env {
        cmd.env("OMMD_MANAGED_SETTINGS_FILE", f);
    } else {
        cmd.env_remove("OMMD_MANAGED_SETTINGS_FILE");
    }
    let out = cmd.output().expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "stderr: {stderr}");
    let requests = requests.lock().unwrap().clone();
    Run { requests, stderr, work }
}

fn model_of(request: &Value) -> String {
    request["model"].as_str().unwrap_or("(missing)").to_string()
}

/// 主會話委派給 `agent_type`，子代理回覆 `SUB-DONE`，主會話再回覆 `MAIN-DONE`。
/// 回傳的 run 裡 requests[0]=主會話，requests[1]=子代理，requests[3]=主會話後續。
fn delegate(
    agent_type: &str,
    model: Option<&str>,
    def_model: Option<&str>,
    settings: Value,
    env_vars: Vec<(&str, &str)>,
    managed: Option<Value>,
) -> Run {
    let mut custom = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}});
    if let Some(m) = def_model {
        custom["reviewer"]["model"] = json!(m);
    }
    let agents = custom.to_string();
    let args = ["-p", "go", "--agents", agents.as_str()];
    let run = ommd(
        &args,
        settings,
        vec![
            tool_use(
                "toolu_main",
                "Agent",
                json!({
                    "description": "d",
                    "prompt": "probe",
                    "subagent_type": agent_type,
                    "model": model
                }),
            ),
            tool_use("toolu_sub", "bash", json!({"command": "touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
        env_vars,
        managed,
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    assert_eq!(
        model_of(&run.requests[0]),
        "moda",
        "主會話請求模型不應變：{}",
        run.stderr
    );
    assert_eq!(
        model_of(&run.requests[3]),
        "moda",
        "主會話後續請求模型不應變：{}",
        run.stderr
    );
    run
}

/// AC-175-19：只設 CLAUDE_CODE_SUBAGENT_MODEL=B，general-purpose → 子代理請求為 B。
#[test]
fn sa425_env_var_wins_over_session() {
    let run = delegate(
        "general-purpose",
        None,
        None,
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);
}

/// AC-175-19：定義 model: C 優先於環境變數 B → C。
#[test]
fn sa425_definition_wins_over_env() {
    let run = delegate(
        "reviewer",
        None,
        Some("opus"),
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "opus", "stderr: {}", run.stderr);
}

/// AC-175-19：環境變數 inherit 與定義 inherit → 主會話模型。
#[test]
fn sa425_env_inherit_and_def_inherit_use_session() {
    let run = delegate(
        "reviewer",
        None,
        Some("inherit"),
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "inherit")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
}

/// AC-175-19：內建 explorer 不受環境變數單獨影響 → 主會話模型。
#[test]
fn sa425_env_explorer_not_affected() {
    let run = delegate(
        "explorer",
        None,
        None,
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
}

/// AC-175-19：內建 plan 不受環境變數單獨影響 → 主會話模型。
#[test]
fn sa425_env_plan_not_affected() {
    let run = delegate(
        "plan",
        None,
        None,
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
}

/// AC-175-19：B 不在 availableModels → 改用主會話模型。
#[test]
fn sa425_env_not_in_availableModels_fallback() {
    let run = delegate(
        "general-purpose",
        None,
        None,
        json!({
            "availableModels": ["moda"],
            "enforceAvailableModels": true
        }),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
    assert!(!run.requests.iter().any(|r| model_of(r) == "sonnet"), "不應送出 sonnet 請求：{}", run.stderr);
}

/// AC-175-20：_FORCE=1 時，工具參數 C 被忽略，環境變數 B 生效。
#[test]
fn sa425_force_overrides_parameter() {
    let run = delegate(
        "general-purpose",
        Some("opus"),
        None,
        json!({}),
        vec![
            ("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet"),
            ("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "1"),
        ],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);
}

/// AC-175-20：_FORCE=1 時，定義 model: C 被忽略，環境變數 B 生效。
#[test]
fn sa425_force_overrides_definition() {
    let run = delegate(
        "reviewer",
        None,
        Some("opus"),
        json!({}),
        vec![
            ("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet"),
            ("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "1"),
        ],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);
}

/// AC-175-20：_FORCE=1 時，定義 inherit 被忽略，環境變數 B 生效。
#[test]
fn sa425_force_overrides_inherit() {
    let run = delegate(
        "reviewer",
        None,
        Some("inherit"),
        json!({}),
        vec![
            ("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet"),
            ("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "1"),
        ],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);
}

/// AC-175-20：_FORCE=1 時，explorer 也使用環境變數 B（_FORCE 覆蓋 explorer 例外）。
#[test]
fn sa425_force_explorer_uses_env() {
    let run = delegate(
        "explorer",
        None,
        None,
        json!({}),
        vec![
            ("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet"),
            ("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "1"),
        ],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);
}

/// AC-175-20：只設 _FORCE=1，無 CLAUDE_CODE_SUBAGENT_Model 值 → 主會話模型。
#[test]
fn sa425_force_only_no_env_value() {
    let run = delegate(
        "general-purpose",
        None,
        None,
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "1")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
}

/// AC-175-20 對照：_FORCE=0 且定義 model: C → C（環境變數不生效）。
#[test]
fn sa425_force_0_definition_wins() {
    let run = delegate(
        "reviewer",
        None,
        Some("opus"),
        json!({}),
        vec![
            ("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet"),
            ("CLAUDE_CODE_SUBAGENT_MODEL_FORCE", "0"),
        ],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "opus", "stderr: {}", run.stderr);
}

/// AC-175-19 補強：定義 model: inherit 與環境變數為實際模型同時存在時，
/// env 後援層不得覆蓋定義，子代理仍採用會話模型。
#[test]
fn sa425_def_inherit_env_real_model_use_session() {
    let run = delegate(
        "reviewer",
        None,
        Some("inherit"),
        json!({}),
        vec![("CLAUDE_CODE_SUBAGENT_MODEL", "sonnet")],
        None,
    );
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
    assert!(
        !run.requests.iter().skip(1).any(|r| model_of(r) == "sonnet"),
        "子代理不應送出 sonnet：{}",
        run.stderr
    );
}
