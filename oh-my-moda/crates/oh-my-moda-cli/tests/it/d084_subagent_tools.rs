//! D-084／REQ-035 FR-035-04、AC-035-17：子代理只拿到其類型 `tools` 清單內的工具。
//!
//! 一律使用 127.0.0.1 scripted stub 與隔離 HOME／settings，不碰真實端點或金鑰。
//! 請求順序：主會話 → 子代理 →（tool_result）子代理 → 主會話。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

/// `-p` 下未限制的子代理工具。
const ALL_TOOLS: [&str; 22] = [
    "Agent", "EnterWorktreeTool", "ExitWorktreeTool", "NotebookEdit", "Skill", "TaskStop",
    "bash", "create_subagent", "edit", "get_subagent", "glob", "grep", "list_subagents",
    "memory", "read", "taskcreate", "taskget", "tasklist", "taskupdate", "terminate_subagent",
    "webfetch", "write",
];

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

fn ommd(args: &[&str], settings: Value, script: Vec<Value>) -> Run {
    let home = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let settings_file = home.path().join("settings.json");
    std::fs::write(&settings_file, settings.to_string()).unwrap();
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
        .current_dir(work.path())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "stderr: {stderr}");
    let requests = requests.lock().unwrap().clone();
    Run { requests, stderr, work }
}

/// 主會話委派給 `agent_type`，子代理呼叫 bash 建立標記檔。
/// bash 一律先列入允許清單，標記檔沒出現就只可能是工具沒有提供。
fn delegate(
    agent_type: &str,
    tools: Option<Value>,
    model: Option<&str>,
    extra: &[&str],
    settings: Value,
) -> Run {
    let mut custom = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R"}});
    if let Some(tools) = tools {
        custom["reviewer"]["tools"] = tools;
    }
    if let Some(model) = model {
        custom["reviewer"]["model"] = json!(model);
    }
    let agents = custom.to_string();
    let mut args = vec!["-p", "go", "--agents", agents.as_str(), "--allowed-tools", "Bash"];
    args.extend_from_slice(extra);
    let run = ommd(
        &args,
        settings,
        vec![
            tool_use("toolu_main", "Agent", json!({"description":"d","prompt":"probe","subagent_type":agent_type})),
            tool_use("toolu_sub", "bash", json!({"command":"touch marker"})),
            text("SUB-DONE"),
            text("MAIN-DONE"),
        ],
    );
    assert_eq!(run.requests.len(), 4, "stderr: {}", run.stderr);
    assert_eq!(tool_names(&run.requests[0]), tool_names(&run.requests[3]), "主會話工具清單不得改變");
    run
}

fn tool_names(request: &Value) -> Vec<String> {
    let mut names: Vec<String> = request["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    names.sort();
    names
}

fn assert_bash_blocked(run: &Run) {
    assert!(!run.work.path().join("marker").exists(), "清單外的 bash 不得執行");
    let messages = run.requests[2]["messages"].as_array().expect("messages");
    let result = messages
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == "toolu_sub")
        .unwrap_or_else(|| panic!("no tool_result: {messages:#?}"));
    assert_eq!(result["is_error"], true, "{result}");
}

#[test]
fn custom_type_only_gets_listed_tools_with_claude_code_names() {
    let run = delegate("reviewer", Some(json!(["Read", "Grep"])), None, &[], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["grep", "read"]);
    assert!(run.requests[1]["system"].to_string().contains("SENTINEL-R"));
    assert_bash_blocked(&run);
}

#[test]
fn custom_type_only_gets_listed_tools_with_lowercase_names() {
    let run = delegate("reviewer", Some(json!(["read", "grep"])), None, &[], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["grep", "read"]);
    assert_bash_blocked(&run);
}

#[test]
fn listed_bash_runs() {
    let run = delegate("reviewer", Some(json!(["Bash"])), None, &[], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["bash"]);
    assert!(run.work.path().join("marker").exists(), "stderr: {}", run.stderr);
}

#[test]
fn builtin_explorer_only_gets_its_listed_tools() {
    let run = delegate("explorer", None, None, &[], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["glob", "grep", "read"]);
    assert_bash_blocked(&run);
}

#[test]
fn unset_or_empty_tools_keep_every_tool() {
    for tools in [None, Some(json!([]))] {
        let run = delegate("reviewer", tools, None, &[], json!({}));
        assert_eq!(tool_names(&run.requests[1]), ALL_TOOLS);
        assert!(run.work.path().join("marker").exists(), "stderr: {}", run.stderr);
    }
}

#[test]
fn custom_type_uses_defined_model_for_child() {
    let run = delegate("reviewer", Some(json!(["Read", "Grep"])), Some("moda-d084-m"), &[], json!({}));
    assert_eq!(run.requests[1]["model"], json!("moda-d084-m"));
    assert_bash_blocked(&run);
}

#[test]
fn custom_type_without_model_keeps_parent_model() {
    let run = delegate("reviewer", None, None, &[], json!({}));
    assert_eq!(run.requests[1]["model"], json!("moda"));
    assert!(run.work.path().join("marker").exists());
}

#[test]
fn tool_excluded_by_parent_settings_stays_unavailable() {
    let run = delegate("reviewer", Some(json!(["Read", "Bash"])), None, &[], json!({"tools": ["read", "agent"]}));
    assert_eq!(tool_names(&run.requests[1]), ["read"]);
    assert_bash_blocked(&run);
    assert!(!run.stderr.contains("unknown tool"), "已知但被排除的工具不警告：{}", run.stderr);
}

#[test]
fn tool_denied_in_parent_session_stays_unavailable() {
    let run = delegate("reviewer", Some(json!(["Read", "Bash"])), None, &["--disallowed-tools", "Bash"], json!({}));
    assert_eq!(tool_names(&run.requests[1]), ["read"]);
    assert_bash_blocked(&run);
}

/// REQ-332 AC-332-07（B3）：`tools` 全是未知名稱時直接拒絕，不送子代理請求。
/// 取代舊行為（以零個工具啟動子代理）；`delegate()` 的其他測試不受影響。
#[test]
fn only_unknown_names_refuses_to_spawn() {
    let agents = json!({"reviewer":{"description":"d","prompt":"SENTINEL-R","tools":["NoSuchTool"]}}).to_string();
    let run = ommd(
        &["-p", "go", "--agents", agents.as_str(), "--allowed-tools", "Bash"],
        json!({}),
        vec![
            tool_use("toolu_main", "Agent", json!({"description":"d","prompt":"probe","subagent_type":"reviewer"})),
            text("MAIN-DONE"),
        ],
    );
    assert_eq!(run.requests.len(), 2, "拒絕時不得送子代理請求；stderr: {}", run.stderr);
    let messages = run.requests[1]["messages"].as_array().expect("messages");
    let result = messages
        .iter()
        .filter_map(|m| m["content"].as_array())
        .flatten()
        .find(|b| b["type"] == "tool_result" && b["tool_use_id"] == "toolu_main")
        .unwrap_or_else(|| panic!("no tool_result: {messages:#?}"));
    assert_eq!(result["is_error"], true, "{result}");
    assert!(result.to_string().contains("would be spawned with zero tools"), "{result}");
    assert!(!run.work.path().join("marker").exists(), "拒絕後不得執行子代理工具");
}

/// `ommd forward-subagent` 走 `Agent::forward_subagent`，與 Agent 工具不同路徑。
#[test]
fn forward_subagent_command_applies_type_tools() {
    let run = ommd(
        &["forward-subagent", "--subagent-type", "explorer", "--prompt", "probe"],
        json!({}),
        vec![text("SUB-DONE")],
    );
    assert_eq!(tool_names(&run.requests[0]), ["glob", "grep", "read"]);
}
