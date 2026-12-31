//! REQ-332 第 1a 段：`.claude/agents/*.md` 代理定義檔（AC-332-01、03、06、07；FR-332-01～04、08～11）。
//!
//! 隔離 HOME、本機 scripted stub、假權杖；以 stub 收到的請求判定（子代理請求＝系統提示含代理內文的請求）。
//! 每個「沒有載入／沒有請求／沒有執行」的斷言都有同目錄的正常代理或對照執行作對照。

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;

pub(crate) const BIN: &str = env!("CARGO_BIN_EXE_ommd");
/// 代理內文的標記；只出現在代理檔內文，因此出現在請求中即表示內文被送進了該請求。
pub(crate) const SENTINEL: &str = "SENTINEL-ZT";

pub(crate) fn read_request(stream: &mut std::net::TcpStream) -> Option<Value> {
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
pub(crate) fn start_stub(script: Vec<Value>) -> (u16, Arc<Mutex<Vec<Value>>>) {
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

pub(crate) fn message(content: Value, stop: &str) -> Value {
    json!({"id":"msg_stub","type":"message","role":"assistant","model":"stub","content":content,
        "stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}})
}

pub(crate) fn text(t: &str) -> Value {
    message(json!([{"type":"text","text":t}]), "end_turn")
}

pub(crate) fn tool_use(name: &str, input: Value) -> Value {
    message(json!([{"type":"tool_use","id":"tu1","name":name,"input":input}]), "tool_use")
}

/// 主會話呼叫 `Agent` 工具。
pub(crate) fn agent_call(subagent_type: &str) -> Value {
    tool_use("Agent", json!({"description":"d","prompt":"go","subagent_type":subagent_type}))
}

/// 代理檔內容；`extra` 為額外的 frontmatter 行（含換行）。
pub(crate) fn agent_file(name: &str, description: &str, extra: &str) -> String {
    format!("---\nname: {name}\ndescription: {description}\n{extra}---\n\n{SENTINEL} 你是 {name}。\n")
}

pub(crate) fn write_file(path: &Path, content: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

pub(crate) struct Run {
    pub(crate) requests: Vec<Value>,
    pub(crate) stderr: String,
    pub(crate) stdout: String,
    pub(crate) success: bool,
}

/// `ommd -p go --output-format stream-json <args>`；HOME 與 settings 隔離，cwd 為 `work`。
pub(crate) fn run(args: &[&str], home: &Path, work: &Path, settings: &Value, script: Vec<Value>) -> Run {
    run_env(args, home, work, settings, script, &[])
}

/// 同上，另在 `ommd` 行程設定環境變數。
pub(crate) fn run_env(
    args: &[&str],
    home: &Path,
    work: &Path,
    settings: &Value,
    script: Vec<Value>,
    extra_env: &[(&str, &str)],
) -> Run {
    let settings_file = home.join("settings.json");
    std::fs::write(&settings_file, settings.to_string()).unwrap();
    let (port, requests) = start_stub(script);
    let out = Command::new(BIN)
        .args(["-p", "go", "--output-format", "stream-json"])
        .args(args)
        .env("HOME", home)
        .env("OMMD_BASE_URL", format!("http://127.0.0.1:{port}"))
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_MODEL", "moda")
        .env("OMMD_SETTINGS_FILE", &settings_file)
        .env_remove("OMMD_API_KEY")
        .current_dir(work)
        .envs(extra_env.iter().copied())
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd -p");
    Run {
        requests: requests.lock().unwrap().clone(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        success: out.status.success(),
    }
}

/// 子代理請求：系統提示含代理內文。
pub(crate) fn is_sub(req: &Value) -> bool {
    req.to_string().contains(SENTINEL)
}

pub(crate) fn sub_count(run: &Run) -> usize {
    run.requests.iter().filter(|r| is_sub(r)).count()
}

/// 請求的工具名稱（排序）。內建工具以小寫名稱出現（`read`、`write`）。
pub(crate) fn tool_names(req: &Value) -> Vec<String> {
    let mut names: Vec<String> = req["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    names.sort();
    names
}

/// stream-json 的 `init` 事件中 `agents` 清單（已登記的代理名稱）。
pub(crate) fn init_agents(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find_map(|v| v["agents"].as_array().map(|a| a.iter().filter_map(|n| n.as_str().map(str::to_string)).collect()))
        .unwrap_or_default()
}

/// 主會話請求（非子代理）中工具定義的 `Agent` 描述。
fn agent_tool_description(run: &Run) -> String {
    run.requests
        .iter()
        .find(|r| !is_sub(r))
        .and_then(|r| r["tools"].as_array())
        .and_then(|tools| tools.iter().find(|t| t["name"] == "Agent"))
        .map(|t| t.to_string())
        .unwrap_or_default()
}

/// 任一請求的訊息（含 tool_result）包含 `needle`。
pub(crate) fn any_request_contains(run: &Run, needle: &str) -> bool {
    run.requests.iter().any(|r| r.to_string().contains(needle))
}

/// 每個測試一組隔離目錄：工作目錄（非 repo）與 HOME。
pub(crate) fn dirs() -> (TempDir, TempDir) {
    (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap())
}

pub(crate) fn project_agent(work: &Path, name: &str, extra: &str) {
    write_file(
        &work.join(".claude/agents").join(format!("{name}.md")),
        &agent_file(name, "Zt test agent", extra),
    );
}

// ---------- AC-332-06：載入、清單、工具與內文 ----------

/// 對照組：專案代理載入；子代理請求只有 `tools` 列出的工具；內文只在子代理的系統提示。
/// 清單文字出現在主會話請求的 `Agent` 工具定義中（FR-332-09）。
#[test]
fn project_agent_loads_with_listed_tools_and_body_only_in_subagent() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("SUB-OK"), text("end")]);
    assert_eq!(sub_count(&r), 1, "子代理請求應恰好一次；stderr={}", r.stderr);
    let sub = r.requests.iter().find(|q| is_sub(q)).unwrap();
    assert_eq!(tool_names(sub), vec!["read".to_string()], "子代理只能有 tools 列出的工具");
    assert!(
        r.requests.iter().filter(|q| !is_sub(q)).all(|q| !q.to_string().contains(SENTINEL)),
        "內文不得出現在主會話請求"
    );
    let desc = agent_tool_description(&r);
    assert!(desc.contains("- zt: Zt test agent (Tools: Read)"), "清單文字缺漏：{desc}");
}

/// 使用者層單獨載入（對照）。
#[test]
fn user_agent_loads_from_home() {
    let (home, work) = dirs();
    write_file(&home.path().join(".claude/agents/zt.md"), &agent_file("zt", "Zt test agent", "tools: Read\n"));
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("SUB-OK"), text("end")]);
    assert_eq!(sub_count(&r), 1, "stderr={}", r.stderr);
}

// ---------- AC-332-07：B3～B5 ----------

/// B5：設定檔的 `Agent(zt)` deny → 清單不列、呼叫回 B5 文字、沒有子代理請求。
#[test]
fn deny_rule_in_settings_refuses_without_subagent_request() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let settings = json!({"permissions": {"deny": ["Agent(zt)"]}});
    let r = run(&[], home.path(), work.path(), &settings, vec![agent_call("zt"), text("end")]);
    assert_eq!(sub_count(&r), 0, "被 deny 的代理不得送子代理請求");
    assert!(
        any_request_contains(&r, "has been denied by permission rule 'Agent(zt)'"),
        "工具結果應為 B5 文字；stderr={}",
        r.stderr
    );
    assert!(!agent_tool_description(&r).contains("- zt:"), "被 deny 的代理不得列入清單");
}

/// 同一 deny 規則由 `--disallowed-tools` 提供（REQ-013 合併進設定）。
#[test]
fn deny_rule_from_cli_disallowed_tools_refuses_without_subagent_request() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let r = run(
        &["--disallowed-tools", "Agent(zt)"],
        home.path(),
        work.path(),
        &json!({}),
        vec![agent_call("zt"), text("end")],
    );
    assert_eq!(sub_count(&r), 0);
    assert!(any_request_contains(&r, "has been denied by permission rule 'Agent(zt)'"), "stderr={}", r.stderr);
}

/// B3：`tools` 全部無法解析 → 工具錯誤，沒有子代理請求。對照組見 `project_agent_loads_*`。
#[test]
fn unresolvable_tools_refuse_without_subagent_request() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: NoSuchTool\n");
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("end")]);
    assert_eq!(sub_count(&r), 0, "tools 全部無效時不得送子代理請求（空清單＝全部工具）");
    assert!(any_request_contains(&r, "would be spawned with zero tools"), "stderr={}", r.stderr);
}

/// `tools` 可解析，但被 `disallowedTools` 全部禁掉 → 同樣拒絕。
#[test]
fn tools_all_disallowed_refuse_without_subagent_request() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\ndisallowedTools: Read\n");
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("end")]);
    assert_eq!(sub_count(&r), 0);
    assert!(any_request_contains(&r, "would be spawned with zero tools"), "stderr={}", r.stderr);
}

/// B4：名稱不存在 → 工具錯誤，列出可用代理；沒有子代理請求。
#[test]
fn unknown_agent_name_is_tool_error_with_no_request() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("nope"), text("end")]);
    assert_eq!(sub_count(&r), 0);
    assert!(any_request_contains(&r, "Invalid subagent_type: nope"), "stderr={}", r.stderr);
}

// ---------- AC-332-01、04：停用與來源 ----------

/// `--bare` 不載入代理檔：`init` 的 agents 清單不含 `zt`；對照：不加旗標時含 `zt`。
#[test]
fn bare_does_not_load_agent_files() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let bare = run(&["--bare"], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(!init_agents(&bare.stdout).contains(&"zt".to_string()), "--bare 不得載入：stdout={}", bare.stdout);
    let plain = run(&[], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(init_agents(&plain.stdout).contains(&"zt".to_string()), "對照：不加 --bare 應載入：stdout={}", plain.stdout);
}

/// `--safe-mode` 不載入代理檔（同上對照）。
#[test]
fn safe_mode_does_not_load_agent_files() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    let safe = run(&["--safe-mode"], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(!init_agents(&safe.stdout).contains(&"zt".to_string()), "--safe-mode 不得載入：stdout={}", safe.stdout);
    let plain = run(&[], home.path(), work.path(), &json!({}), vec![text("end")]);
    assert!(init_agents(&plain.stdout).contains(&"zt".to_string()), "對照：stdout={}", plain.stdout);
}

/// `--setting-sources user`：只載入使用者層；專案層的 `pz` 不載入（AC-332-01 A10）。
#[test]
fn setting_sources_user_loads_only_user_layer() {
    let (home, work) = dirs();
    project_agent(work.path(), "pz", "tools: Read\n");
    write_file(&home.path().join(".claude/agents/uz.md"), &agent_file("uz", "User agent", "tools: Read\n"));
    let args = ["--setting-sources", "user"];
    let user = run(&args, home.path(), work.path(), &json!({}), vec![agent_call("uz"), text("SUB-OK"), text("end")]);
    assert_eq!(sub_count(&user), 1, "使用者層應載入；stderr={}", user.stderr);
    let proj = run(&args, home.path(), work.path(), &json!({}), vec![agent_call("pz"), text("end")]);
    assert_eq!(sub_count(&proj), 0, "專案層不得載入");
    assert!(any_request_contains(&proj, "Invalid subagent_type: pz"), "stderr={}", proj.stderr);
}

/// `--setting-sources project`：只載入專案層；使用者層的 `uz` 不載入（對照：專案層 `pz` 可用）。
#[test]
fn setting_sources_project_loads_only_project_layer() {
    let (home, work) = dirs();
    project_agent(work.path(), "pz", "tools: Read\n");
    write_file(&home.path().join(".claude/agents/uz.md"), &agent_file("uz", "User agent", "tools: Read\n"));
    let args = ["--setting-sources", "project"];
    let proj = run(&args, home.path(), work.path(), &json!({}), vec![agent_call("pz"), text("SUB-OK"), text("end")]);
    assert_eq!(sub_count(&proj), 1, "專案層應載入；stderr={}", proj.stderr);
    let user = run(&args, home.path(), work.path(), &json!({}), vec![agent_call("uz"), text("end")]);
    assert_eq!(sub_count(&user), 0, "使用者層不得載入");
    assert!(any_request_contains(&user, "Invalid subagent_type: uz"), "stderr={}", user.stderr);
}

// ---------- AC-332-03：略過與警告 ----------

/// 壞檔只略過該檔；正常代理照常可用，程式結束碼為 0（AC-332-03）。
#[test]
fn broken_file_is_skipped_and_good_agent_still_works() {
    let (home, work) = dirs();
    project_agent(work.path(), "zt", "tools: Read\n");
    write_file(&work.path().join(".claude/agents/bad.md"), "---\nname: bad\n---\nno description\n");
    write_file(&work.path().join(".claude/agents/yaml.md"), "---\nname: [oops\n---\nx\n");
    let r = run(&[], home.path(), work.path(), &json!({}), vec![agent_call("zt"), text("SUB-OK"), text("end")]);
    assert!(r.success, "壞檔不得使程式失敗；stderr={}", r.stderr);
    assert_eq!(sub_count(&r), 1, "壞檔不得影響正常代理；stderr={}", r.stderr);
    assert!(!agent_tool_description(&r).contains("- bad:"));
}

// ---------- FR-332-07：1a 未支援欄位 ----------

/// `permissionMode` 已套用（不再只警告「尚未支援」）：
/// - `bypassPermissions` 轉為 `None`，不放寬主會話模式；main default → 需要核准，out.txt 不存在。
/// - 對照：主會話 bypassPermissions → out.txt 存在。
#[test]
fn permission_mode_is_applied_not_just_warned() {
    let agent = "tools: write\npermissionMode: bypassPermissions\n";
    let script = || {
        vec![
            agent_call("zt"),
            tool_use("write", json!({"path": "out.txt", "content": "x"})),
            text("sub-end"),
            text("end"),
        ]
    };

    let (home, work) = dirs();
    project_agent(work.path(), "zt", agent);
    let plain = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(!plain.stderr.contains("尚未支援"), "permissionMode 已支援，不應出現「尚未支援」；stderr={}", plain.stderr);
    let sub = plain.requests.iter().find(|q| is_sub(q)).expect("子代理應執行");
    assert_eq!(tool_names(sub), vec!["write".to_string()]);
    assert!(!work.path().join("out.txt").exists(), "agent bypassPermissions 不放寬 main default");

    let (home2, work2) = dirs();
    project_agent(work2.path(), "zt", agent);
    let bypass = run(&["--permission-mode", "bypassPermissions"], home2.path(), work2.path(), &json!({}), script());
    assert!(work2.path().join("out.txt").exists(), "對照：bypassPermissions 主會話應能寫入；stderr={}", bypass.stderr);
}

/// 代理檔的 `hooks` 需資料夾受信任才執行：未受信任時 PreToolUse 被略過並寫警告，代理仍可委派；標記檔不存在。
/// 對照：同一段 hooks 放在 settings.json 時，子代理的 `read` 會觸發並建立標記檔。
#[test]
fn agent_file_hooks_need_a_trusted_folder_and_settings_hooks_run() {
    let hooks_for = |marker: &Path| {
        json!({"PreToolUse": [{"matcher": "Read", "hooks": [{"type": "command", "command": format!("touch {}", marker.display())}]}]})
    };
    let script = || vec![agent_call("zt"), tool_use("read", json!({"path": "input.txt"})), text("sub-end"), text("end")];

    let (home, work) = dirs();
    std::fs::write(work.path().join("input.txt"), "hello").unwrap();
    let marker = work.path().join("agent-hook-ran");
    let agent_hooks = format!("tools: read\nhooks:\n  PreToolUse:\n    - matcher: Read\n      hooks:\n        - type: command\n          command: touch {}\n", marker.display());
    project_agent(work.path(), "zt", &agent_hooks);
    let r = run(&[], home.path(), work.path(), &json!({}), script());
    assert!(r.stderr.contains("PreToolUse 已略過"), "應警告略過：stderr={}", r.stderr);
    assert!(r.stderr.contains("未受信任"), "應說明未受信任：stderr={}", r.stderr);
    assert!(sub_count(&r) >= 1, "代理仍應可委派");
    assert!(!marker.exists(), "代理檔的 hooks 不得執行");

    let (home2, work2) = dirs();
    std::fs::write(work2.path().join("input.txt"), "hello").unwrap();
    let marker2 = work2.path().join("settings-hook-ran");
    project_agent(work2.path(), "zt", "tools: read\n");
    let settings = json!({"hooks": hooks_for(&marker2)});
    let control = run(&[], home2.path(), work2.path(), &settings, script());
    assert!(control.success, "stderr={}", control.stderr);
    assert!(any_request_contains(&control, "hello"), "對照前提：子代理的 read 應讀到檔案內容；stderr={}", control.stderr);
    assert!(marker2.exists(), "對照：settings.json 的 hooks 應在子代理的 read 時執行；stderr={}", control.stderr);
}
