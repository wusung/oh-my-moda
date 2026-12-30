//! D-098 第 8 點：CLI 層的 `McpEvents` 工具（列出事件，互動模式）。
//!
//! 在 PTY 上執行真正的 ommd；模型由 stub 控制，第一個回合由 stub 指令模型呼叫
//! McpEvents（或不呼叫），從第二個請求開始斷言工具結果。會改變行程環境變數，
//! 每個測試第一行寫 `isolated!();`。
//!
//! 三台伺服器：ev（宣告事件，two_pages）、noev（新版不宣告擴充）、
//! err（宣告但 events/list 失敗）。

#![cfg(target_os = "linux")]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::*;
use crate::d217_support::{Sandbox, STEP};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../oh-my-moda-mcp/tests/fixtures/d098_events_server.py"
);
const SIZE: (u16, u16) = (100, 30);

/// 三台伺服器的 mcp.json；每台寫自己的紀錄檔（argv[2]）。
fn config(sb: &Sandbox) -> PathBuf {
    let log_ev = sb.path("tmp/ev.log");
    let log_noev = sb.path("tmp/noev.log");
    let log_err = sb.path("tmp/err.log");
    let config = serde_json::json!({
        "mcpServers": {
            "ev": {"command": "python3", "args": ["-I", SERVER, "two_pages", log_ev.to_str().unwrap()], "env": {}},
            "noev": {"command": "python3", "args": ["-I", SERVER, "no_ext", log_noev.to_str().unwrap()], "env": {}},
            "err": {"command": "python3", "args": ["-I", SERVER, "events_error", log_err.to_str().unwrap()], "env": {}},
        }
    });
    let path = sb.path("mcp.json");
    fs::write(&path, config.to_string()).unwrap();
    path
}

/// 等假伺服器紀錄檔出現 tools/list（代表連線並完成工具清單探測）。
fn wait_tools_list(sb: &Sandbox, server: &str) {
    let log = sb.path(&format!("tmp/{server}.log"));
    let start = Instant::now();
    loop {
        if fs::read_to_string(&log)
            .unwrap_or_default()
            .lines()
            .any(|l| l.contains("\"method\":\"tools/list\""))
        {
            return;
        }
        assert!(start.elapsed() < STEP, "{server} 沒有送出 tools/list");
        thread::sleep(Duration::from_millis(5));
    }
}

/// 讀取伺服器紀錄檔中所有 method。
fn methods(sb: &Sandbox, server: &str) -> Vec<String> {
    fs::read_to_string(sb.path(&format!("tmp/{server}.log")))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("method").and_then(Value::as_str).map(String::from))
        .collect()
}

/// 有沒有任何 events/ 開頭的方法。
fn has_events_method(sb: &Sandbox) -> bool {
    ["ev", "noev", "err"].iter().any(|server| {
        methods(sb, server)
            .iter()
            .any(|m| m.starts_with("events/"))
    })
}

/// 找請求 `turn`（0 起算）中最晚的 tool_result 內容。
fn tool_result(requests: &[Value], turn: usize) -> Option<Value> {
    let Some(messages) = requests.get(turn).and_then(|r| r.get("messages")).and_then(|m| m.as_array()) else {
        return None;
    };
    for m in messages.iter().rev() {
        let Some(blocks) = m.get("content").and_then(|c| c.as_array()) else { continue };
        for b in blocks.iter().rev() {
            if b.get("type").and_then(Value::as_str) == Some("tool_result") {
                return b.get("content").cloned();
            }
        }
    }
    None
}

/// 請求 `turn` 所提供的工具名稱清單。
fn tool_names(requests: &[Value], turn: usize) -> Vec<String> {
    let Some(tools) = requests.get(turn).and_then(|r| r.get("tools")).and_then(|t| t.as_array()) else {
        return Vec::new();
    };
    tools.iter().filter_map(|t| t.get("name").and_then(Value::as_str).map(String::from)).collect()
}

fn start(sb: &Sandbox, port: u16, extra_args: &[&str], envs: &[(&str, &str)]) -> Term {
    let path = config(sb);
    let path_str = path.to_str().unwrap();
    let mut args: Vec<&str> = vec!["--interactive", "--mcp-config", path_str];
    args.extend_from_slice(extra_args);
    let mut cmd = sb.command(port, &args);
    cmd.envs(envs.iter().copied());
    Term::spawn(cmd, SIZE)
}

fn ready(term: &Term) {
    term.wait("輸入提示", |s| crate::d214_support::idle(s));
}

/// 送第一則訊息並等回合結束，回傳 stub 收到的全部請求。
fn first_turn(term: &mut Term, stub: &Stub, port: u16) -> Vec<Value> {
    term.send("go\r");
    term.wait_done(1);
    stub.requests()
}

/// 8-1：CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS=1 → tools 有 McpEvents；呼叫 McpEvents({})
/// → 工具結果含伺服器名稱、build.finished、說明、inputSchema 與 payloadSchema 內各一個
/// 獨特的屬性名稱；純 webhook 事件不在結果中。
#[test]
fn t1_env_var_1_lists_events() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({"name": "McpEvents", "input": {}}))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);

    // tools 有 McpEvents（第一個請求）
    assert!(
        tool_names(&requests, 0).iter().any(|n| n == "McpEvents"),
        "McpEvents 應在工具清單：{requests:?}"
    );
    // 工具結果（第二個請求）：含伺服器名稱、build.finished、說明、兩個 schema 的獨特屬性
    let result = tool_result(&requests, 1).expect("應有 tool_result");
    let s = result.to_string();
    assert!(s.contains("ev"), "結果應含伺服器名稱：{s}");
    assert!(s.contains("build.finished"), "結果應含 build.finished：{s}");
    assert!(s.contains("A build finished"), "結果應含說明：{s}");
    assert!(s.contains("branch"), "inputSchema 應含 branch：{s}");
    assert!(s.contains("ok"), "payloadSchema 應含 ok：{s}");
    assert!(!s.contains("webhook.only"), "純 webhook 事件不應在結果中：{s}");
    // 紀錄：呼叫前沒有 events/，呼叫後有 events/list
    assert!(!has_events_method(&sb), "呼叫前不應有 events/ 方法");
    assert!(methods(&sb, "ev").iter().any(|m| m == "events/list"), "應送 events/list");
}

/// 8-2：還沒呼叫工具時紀錄沒有 events/；呼叫後有 events/list（對照）。
#[test]
fn t2_no_events_method_before_call() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({"name": "McpEvents", "input": {}}))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    assert!(!has_events_method(&sb), "呼叫前不應有 events/ 方法");
    let _requests = first_turn(&mut term, &_stub_api, port);
    assert!(methods(&sb, "ev").iter().any(|m| m == "events/list"), "呼叫後應有 events/list");
}

/// 8-3：沒有環境變數 → 沒有 McpEvents（以情境 1 為對照，mcp__ 工具仍在）。
#[test]
fn t3_no_env_no_mcp_events() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![Reply::Whole("done".into())]);
    let mut term = start(&sb, port, &[], &[]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let names = tool_names(&requests, 0);
    assert!(!names.iter().any(|n| n == "McpEvents"), "沒有開關時不應有 McpEvents：{names:?}");
    assert!(
        names.iter().any(|n| n.starts_with("mcp__")),
        "伺服器工具仍在，證明已連線：{names:?}"
    );
}

/// 8-3b：伺服器沒有宣告事件 → 沒有 McpEvents（以情境 1 為對照，mcp__ 工具仍在）。
#[test]
fn t3b_server_no_events_no_mcp_events() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![Reply::Whole("done".into())]);
    // 只連 noev（不宣告事件），log 路徑與三台伺服器設定不同，避免碰撞
    let path = sb.path("mcp.json");
    let log = sb.path("tmp/noev_only.log");
    fs::write(
        &path,
        json!({"mcpServers": {"noev": {"command": "python3", "args": ["-I", SERVER, "no_ext", log.to_str().unwrap()], "env": {}}}}).to_string(),
    )
    .unwrap();
    let mut cmd = sb.command(port, &["--interactive", "--mcp-config", path.to_str().unwrap()]);
    cmd.env("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1");
    let mut term = Term::spawn(cmd, SIZE);
    let started = Instant::now();
    loop {
        if fs::read_to_string(&log).unwrap_or_default().contains("tools/list") {
            break;
        }
        assert!(started.elapsed() < STEP, "noev 沒有連線");
        thread::sleep(Duration::from_millis(5));
    }
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let names = tool_names(&requests, 0);
    assert!(!names.iter().any(|n| n == "McpEvents"), "伺服器不宣告事件時不應有 McpEvents：{names:?}");
    assert!(
        names.iter().any(|n| n.starts_with("mcp__")),
        "伺服器工具仍在：{names:?}"
    );
}

/// 8-3c：deny McpEvents → 沒有 McpEvents（以情境 1 為對照，mcp__ 工具仍在）。
#[test]
fn t3c_deny_mcp_events() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![Reply::Whole("done".into())]);
    let mut term = start(
        &sb,
        port,
        &["--disallowed-tools", "McpEvents"],
        &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")],
    );
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let names = tool_names(&requests, 0);
    assert!(!names.iter().any(|n| n == "McpEvents"), "被 deny 時不應有 McpEvents：{names:?}");
    assert!(
        names.iter().any(|n| n.starts_with("mcp__")),
        "伺服器工具仍在：{names:?}"
    );
}

/// 8-4：-p 加環境變數 → 沒有 McpEvents，mcp__ 工具仍在。
#[test]
fn t4_print_mode_no_mcp_events() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![Reply::Whole("done".into())]);
    let path = config(&sb);
    let mut cmd = sb.command(port, &["-p", "go", "--mcp-config", path.to_str().unwrap()]);
    cmd.env("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1");
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("McpEvents"), "-p 模式不應有 McpEvents：{stdout}");
    assert!(stdout.contains("mcp__"), "-p 模式伺服器工具仍在：{stdout}");
}

/// 8-5a：McpEvents({"server": "nope"}) → 錯誤（伺服器未設定）。
#[test]
fn t5a_unknown_server_error() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({"name": "McpEvents", "input": {"server": "nope"}}))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let result = tool_result(&requests, 1).expect("應有 tool_result");
    let s = result.to_string();
    assert!(
        s.contains("not configured") || s.contains("nope"),
        "未設定伺服器應回錯誤：{s}"
    );
    assert!(!has_events_method(&sb), "不應送 events/stream");
}

/// 8-5b：兩台伺服器中沒有宣告事件的那台（noev） → 錯誤 does not offer events。
#[test]
fn t5b_no_events_server_error() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({"name": "McpEvents", "input": {"server": "noev"}}))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let result = tool_result(&requests, 1).expect("應有 tool_result");
    let s = result.to_string();
    assert!(
        s.contains("does not offer events"),
        "不宣告事件的伺服器應回 does not offer events：{s}"
    );
}

/// 8-5c：McpEvents({"server": …, "event": "build.finished"}) → 錯誤（訂閱尚未開放）。
#[test]
fn t5c_event_param_error() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({
            "name": "McpEvents",
            "input": {"server": "ev", "event": "build.finished"}
        }))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let result = tool_result(&requests, 1).expect("應有 tool_result");
    let s = result.to_string();
    assert!(
        s.contains("subscribing to MCP events is not available yet"),
        "帶 event 應回訂閱尚未開放錯誤：{s}"
    );
    assert!(!has_events_method(&sb), "不應送 events/stream");
}

/// 8-6：兩台伺服器，一台的 events/list 失敗（err）→ 另一台（ev）的事件仍列出，
/// 失敗的在 unavailable（server、reason）。
#[test]
fn t6_one_server_failure_still_lists() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub_api, port) = Stub::start(vec![
        Reply::Stream(vec![Step::Tool(json!({"name": "McpEvents", "input": {}}))]),
        Reply::Whole("done".into()),
    ]);
    let mut term = start(&sb, port, &[], &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")]);
    wait_tools_list(&sb, "ev");
    ready(&term);
    let requests = first_turn(&mut term, &_stub_api, port);
    let result = tool_result(&requests, 1).expect("應有 tool_result");
    let s = result.to_string();
    assert!(s.contains("build.finished"), "ev 的事件仍應列出：{s}");
    assert!(
        s.contains("unavailable") && s.contains("err"),
        "失敗的伺服器應列在 unavailable：{s}"
    );
    assert!(methods(&sb, "err").iter().any(|m| m == "events/list"), "err 也送了 events/list 並失敗");
}
