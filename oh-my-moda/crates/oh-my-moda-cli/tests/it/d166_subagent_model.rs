//! D-166：子代理使用指定的模型（REQ-175 FR-175-11(a)、FR-175-16；AC-175-11、17、18）。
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

fn ommd(args: &[&str], settings: Value, script: Vec<Value>, managed: Option<Value>) -> Run {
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

/// 主會話委派給 `agent_type`，子代理回覆 `SUB-DONE`，主會話再回覆 `MAIN-DONE`。
/// `model`：子代理工具參數；`def_model`：代理定義的 model；`settings`：允許／拒絕清單；
/// `managed`：managed settings（可擱置 `deniedModels`）。
fn delegate(
    agent_type: &str,
    model: Option<&str>,
    def_model: Option<&str>,
    settings: Value,
    managed: Option<Value>,
) -> Run {
    let mut custom = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}});
    if let Some(m) = def_model {
        custom["reviewer"]["model"] = json!(m);
    }
    let agents = custom.to_string();
    let mut args = vec!["-p", "go", "--agents", agents.as_str()];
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
        managed,
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    // 第 6 點：主會話請求與後續請求的模型都不變（皆為會話模型 moda）。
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

/// 僅透過 `--agents` 傳遞定義與 model（不經 `delegate`，方便控管 managed 設定）。
fn delegate_managed(agent_type: &str, model: Option<&str>, def_model: Option<&str>, settings: Value, managed: Option<Value>) -> Run {
    let mut custom = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}});
    if let Some(m) = def_model {
        custom["reviewer"]["model"] = json!(m);
    }
    let agents = custom.to_string();
    let mut args = vec!["-p", "go", "--agents", agents.as_str()];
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
        managed,
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    run
}

fn model_of(request: &Value) -> String {
    request["model"].as_str().unwrap_or("(missing)").to_string()
}

fn stderr_warning_count(run: &Run) -> usize {
    run.stderr.matches("Subagent model '").count()
}

/// 1. 參數 A＋定義 B → A；只有定義 B → B；定義 `inherit` → 會話模型；都沒有 → 會話模型。
#[test]
fn d166_param_wins_over_def_and_def_wins_over_session() {
    // 參數 A + 定義 B → A
    let run = delegate("reviewer", Some("opus"), Some("sonnet"), json!({}), None);
    assert_eq!(model_of(&run.requests[1]), "opus", "stderr: {}", run.stderr);

    // 只有定義 B → B
    let run = delegate("reviewer", None, Some("sonnet"), json!({}), None);
    assert_eq!(model_of(&run.requests[1]), "sonnet", "stderr: {}", run.stderr);

    // 定義 inherit → 會話模型（moda）
    let run = delegate("reviewer", None, Some("inherit"), json!({}), None);
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);

    // 都沒有 → 會話模型（moda）
    let run = delegate("reviewer", None, None, json!({}), None);
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
}

/// 2. 參數 `inherit` → 工具錯誤，子代理請求 0 次。
#[test]
fn d166_param_inherit_is_tool_error() {
    let agents = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}}).to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str()],
        json!({}),
        vec![
            tool_use(
                "toolu_main",
                "Agent",
                json!({
                    "description": "d",
                    "prompt": "probe",
                    "subagent_type": "reviewer",
                    "model": "inherit"
                }),
            ),
            text("MAIN-DONE"),
        ],
        None,
    );
    // 拒絕時不得送子代理請求
    assert_eq!(run.requests.len(), 2, "stderr: {}", run.stderr);
    let messages = run.requests[1]["messages"].as_array().expect("messages");
    let result = messages
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == "toolu_main")
        .unwrap_or_else(|| panic!("no tool_result: {messages:#?}"));
    assert_eq!(result["is_error"], true, "{result}");
    assert!(!run.stderr.contains("Subagent model"), "不應印清單外警告：{}", run.stderr);
}

/// 3. 模型 B 的子代理再啟動未指定模型的子代理 → B。
#[test]
fn d166_nested_subagent_inherits_parent_model() {
    // 第一層：定義 model = opus → 子代理用 opus
    // 第二層：子代理（定義 model = opus）再開沒指定 model 的子代理 → 用 opus
    let agents = json!({
        "reviewer":{"description":"d","prompt":"SENTINEL-R","model":"opus"},
        "inner":{"description":"d","prompt":"INNER"}
    }).to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str()],
        json!({}),
        vec![
            // 主會話請求（模型 = moda）
            tool_use("toolu_main", "Agent", json!({
                "description": "d", "prompt": "probe",
                "subagent_type": "reviewer",
                "model": None::<Value>
            })),
            // 子代理（reviewer）請求，模型應為 opus
            tool_use("toolu_sub", "Agent", json!({
                "description": "d", "prompt": "inner probe",
                "subagent_type": "inner",
                "model": None::<Value>
            })),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
        None,
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    assert_eq!(model_of(&run.requests[0]), "moda", "主會話模型不應變：{}", run.stderr);
    assert_eq!(model_of(&run.requests[1]), "opus", "第一層子代理應用 opus：{}", run.stderr);
    assert_eq!(model_of(&run.requests[2]), "opus", "第二層子代理應沿用第一層的 opus：{}", run.stderr);
}

/// 4. 清單只有會話模型，`opus` 分別由參數、定義指定 → 啟動成功，子代理用會話模型，
/// 沒有 `opus` 請求，stderr 恰一行警告，含兩個模型名稱。（deniedModels 是 managed-only
/// 鍵，文件層設定會被忽略；這裡以 availableModels 僅含會話模型來測試清單外行為。）
#[test]
fn d166_list_only_session_opus_param_and_def_fallback_with_warning() {
    // 允許清單只有會話模型（moda），opus 不在清單內
    let settings = json!({
        "availableModels": ["moda"],
        "enforceAvailableModels": true
    });

    // 參數 opus → 清單外，改用會話模型，stderr 恰一行警告
    let run = delegate("reviewer", Some("opus"), None, settings.clone(), None);
    assert_eq!(model_of(&run.requests[1]), "moda", "子代理應改用會話模型：{}", run.stderr);
    assert!(!run.requests.iter().any(|r| model_of(r) == "opus"), "不應送出 opus 請求：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 1, "stderr 恰一行警告：{}", run.stderr);
    assert!(run.stderr.contains("opus") && run.stderr.contains("moda"), "警告應含兩個模型名稱：{}", run.stderr);

    // 定義 opus → 同上
    let run = delegate("reviewer", None, Some("opus"), settings.clone(), None);
    assert_eq!(model_of(&run.requests[1]), "moda", "定義 opus 應改用會話模型：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 1, "stderr 恰一行警告：{}", run.stderr);
    assert!(run.stderr.contains("opus") && run.stderr.contains("moda"), "警告應含兩個模型名稱：{}", run.stderr);
}

/// 4b. 拒絕清單結果相同（deniedModels 僅在 managed 層有效）：managed 為
/// `{"deniedModels": ["opus"]}` 時，參數 opus 與定義 opus 各一次，子代理用 moda、
/// 沒有 opus 請求、stderr 恰一行警告；對照：指定 sonnet → 用 sonnet，沒有警告。
#[test]
fn d166_denylist_managed_fallback_and_contrast() {
    let managed = json!({"deniedModels": ["opus"]});
    let settings = json!({});

    // 參數 opus → 被 deny，改用會話模型，stderr 恰一行警告
    let run = delegate("reviewer", Some("opus"), None, settings.clone(), Some(managed.clone()));
    assert_eq!(model_of(&run.requests[1]), "moda", "deny 下參數 opus 應改用會話模型：{}", run.stderr);
    assert!(!run.requests.iter().any(|r| model_of(r) == "opus"), "不應送出 opus 請求：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 1, "stderr 恰一行警告：{}", run.stderr);
    assert!(run.stderr.contains("opus") && run.stderr.contains("moda"), "警告應含兩個模型名稱：{}", run.stderr);

    // 定義 opus → 同上
    let run = delegate("reviewer", None, Some("opus"), settings.clone(), Some(managed.clone()));
    assert_eq!(model_of(&run.requests[1]), "moda", "deny 下定義 opus 應改用會話模型：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 1, "stderr 恰一行警告：{}", run.stderr);
    assert!(run.stderr.contains("opus") && run.stderr.contains("moda"), "警告應含兩個模型名稱：{}", run.stderr);

    // 對照：指定 sonnet（未被 deny）→ 用 sonnet，沒有警告
    let run = delegate("reviewer", Some("sonnet"), None, settings.clone(), Some(managed));
    assert_eq!(model_of(&run.requests[1]), "sonnet", "sonnet 未被 deny 應用 sonnet：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 0, "sonnet 未被 deny 不應有警告：{}", run.stderr);
}

/// 5. 對照：未指定模型 → 沒有警告；清單含參數的模型、不含定義的模型 → 用參數，沒有警告。
#[test]
fn d166_contrast_no_warning_when_allowed() {
    // 未指定模型 → 沒有警告
    let run = delegate("reviewer", None, None, json!({}), None);
    assert_eq!(model_of(&run.requests[1]), "moda", "stderr: {}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 0, "未指定模型不應有警告：{}", run.stderr);

    // 清單含參數的模型（opus）、不含定義的模型（sonnet）→ 用參數，沒有警告
    let settings = json!({
        "availableModels": ["moda", "opus"],
        "deniedModels": [],
        "enforceAvailableModels": true
    });
    let run = delegate("reviewer", Some("opus"), Some("sonnet"), settings, None);
    assert_eq!(model_of(&run.requests[1]), "opus", "參數在清單內應用參數：{}", run.stderr);
    assert_eq!(stderr_warning_count(&run), 0, "參數在清單內不應有警告：{}", run.stderr);
}

/// 6. 每項都確認主會話後續請求的模型不變（requests[0] 與 requests[3] 都是主會話，模型皆為 moda）。
#[test]
fn d166_main_session_model_unchanged() {
    let run = delegate("reviewer", Some("opus"), Some("sonnet"), json!({
        "availableModels": ["moda", "opus", "sonnet"],
        "deniedModels": [],
        "enforceAvailableModels": true
    }), None);
    assert_eq!(model_of(&run.requests[0]), "moda", "主會話請求模型不應變：{}", run.stderr);
    assert_eq!(model_of(&run.requests[3]), "moda", "主會話後續請求模型不應變：{}", run.stderr);
}
