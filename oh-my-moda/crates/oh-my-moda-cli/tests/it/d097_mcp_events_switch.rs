//! D-097：MCP 事件開關改用環境變數（REQ-261 AC-261-01）。
//!
//! 以真實 ommd 與假 MCP 伺服器驗證：開啟時送給模型的工具有 `McpEvents`，關閉時沒有。
//! 五個情境都檢查伺服器自己的工具在清單中，證明伺服器已連上。
//! 會改變行程環境變數，每個測試第一行寫 `isolated!();`。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::{Sandbox, STEP};
use serde_json::json;
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/d098_events_server.py");
const SWITCH: &str = "CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS";
/// 舊鍵棄用警告的特徵字串（與 crates/oh-my-moda-config/src/mcp_events.rs 的 eprintln 一致）。
const DEPRECATED: &str = "key \"mcpEventSubscriptions\" is deprecated";

/// 啟動互動會話，等伺服器連上後送兩則訊息；檢查第二則請求的工具與棄用警告的次數。
#[track_caller]
fn check(sb: &Sandbox, envs: &[(&str, &str)], offered: bool, warnings: usize) {
    let log = sb.path("tmp/ev.log");
    let config = sb.path("mcp.json");
    let server = json!({"command": "python3", "args": ["-I", SERVER, "webhook", log]});
    std::fs::write(&config, json!({"mcpServers": {"ev": server}}).to_string()).unwrap();
    let (stub, port) = Stub::start(vec![Reply::Sse(vec![text("WARM")]), Reply::Sse(vec![text("DONE")])]);
    let mut cmd = sb.command(port, &["--interactive", "--mcp-config", config.to_str().unwrap()]);
    cmd.envs(envs.iter().copied());
    let mut term = Term::spawn(cmd, (100, 30));

    // 互動模式不等 MCP 連線：伺服器回過 tools/list、暖身回合結束後，第二則請求一定帶著它的工具。
    let deadline = Instant::now() + STEP;
    while !std::fs::read_to_string(&log).unwrap_or_default().contains("tools/list") {
        assert!(Instant::now() < deadline, "伺服器沒有連上");
        std::thread::sleep(Duration::from_millis(10));
    }
    term.send("warm\r");
    term.wait_done(1);
    term.send("go\r");
    term.wait_done(2);

    let request = stub.request(2);
    let tools: Vec<&str> = request["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert!(tools.contains(&"mcp__ev__echo"), "{tools:?}");
    assert_eq!(tools.contains(&"McpEvents"), offered, "{tools:?}");
    let raw = String::from_utf8_lossy(&term.raw()).into_owned();
    assert_eq!(raw.matches(DEPRECATED).count(), warnings, "{raw}");
}

#[test]
fn t1_no_env_no_settings_no_subscription() {
    crate::isolated::isolated!();
    check(&Sandbox::new(), &[], false, 0);
}

#[test]
fn t2_env_var_1_subscribed() {
    crate::isolated::isolated!();
    check(&Sandbox::new(), &[(SWITCH, "1")], true, 0);
}

#[test]
fn t3_user_settings_env_1_subscribed() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"env": {SWITCH: "1"}}));
    check(&sb, &[], true, 0);
}

#[test]
fn t4_project_local_settings_env_1_no_subscription() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    for file in ["settings.json", "settings.local.json"] {
        std::fs::write(sb.path("proj/.claude").join(file), json!({"env": {SWITCH: "1"}}).to_string()).unwrap();
    }
    check(&sb, &[], false, 0);
}

#[test]
fn t5_legacy_key_true_subscribed_with_one_warning() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"mcpEventSubscriptions": true}));
    check(&sb, &[], true, 1);
}
