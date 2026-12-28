//! D-097：MCP 事件開關改用環境變數（REQ-261 AC-261-01）。
//!
//! 以真實 ommd＋stub MCP server 驗證開關：開啟時 stub server 推送的事件會以
//! `MCP ev: [info] EV-nn` 印在畫面上；關閉時不訂閱，伺服器推送直接丟棄。
//! 會改變行程環境變數，每個測試第一行寫 `isolated!();`。
#![cfg(target_os = "linux")]

use crate::d214_support::stub::Stub;
use crate::d214_support::Term;
use crate::d217_support::Sandbox;
use serde_json::json;
use std::thread;
use std::time::Duration;

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d252_mcp_events.py");
/// 舊鍵棄用警告的特徵字串（與 crates/oh-my-moda-config/src/mcp_events.rs 的 eprintln 一致）。
const DEPRECATED: &str = "key \"mcpEventSubscriptions\" is deprecated";
/// 訂閱啟用後畫面會出現的事件標記。
const EVENT_MARK: &str = "MCP ev:";
const SIZE: (u16, u16) = (100, 30);

/// 啟動互動 ommd，連上 stub MCP server（server 待 trigger 檔出現才推事件）。
/// 一律傳入 `--mcp-config` 指向測試自建的 mcp.json。
fn start(sb: &Sandbox, port: u16, extra_args: &[&str], envs: &[(&str, &str)]) -> Term {
    let trigger = sb.path("tmp/trigger");
    let config = serde_json::json!({"mcpServers": {"ev": {"command": "python3", "args": ["-I", SERVER, trigger.to_str().unwrap()]}}});
    let path = sb.path("mcp.json");
    std::fs::write(&path, config.to_string()).unwrap();
    let path_str = path.to_str().unwrap();
    let mut args: Vec<&str> = vec!["--interactive", "--mcp-config", path_str];
    args.extend_from_slice(extra_args);
    let mut cmd = sb.command(port, &args);
    cmd.envs(envs.iter().copied());
    Term::spawn(cmd, SIZE)
}

/// 寫 trigger，讓 server 推 40 個事件（每個 8 ms）。
fn trigger(sb: &Sandbox) {
    std::fs::write(sb.path("tmp/trigger"), "").unwrap();
}

/// 等啟動完成：畫面出現閒置輸入提示（與 d214 既有等待方式一致），避免 ommd 啟動慢時 quiet 誤過。
fn ready(term: &Term) {
    term.wait("輸入提示", |s| crate::d214_support::idle(s));
}

/// 斷言：沒有訂閱事件，也沒有棄用警告。
fn quiet(term: &Term) {
    thread::sleep(Duration::from_secs(2));
    let binding = term.raw();
    let raw = String::from_utf8_lossy(&binding);
    assert!(
        !raw.contains(EVENT_MARK),
        "不應有訂閱事件；畫面：\n{}",
        term.screen().all().join("\n")
    );
    assert!(
        !raw.contains(DEPRECATED),
        "不應有棄用警告：\n{}",
        raw
    );
}

/// 等事件推完，回傳原始輸出供後續斷言。
fn wait_events(term: &mut Term) -> String {
    term.wait("最後的事件", |s| {
        s.all()
            .iter()
            .any(|line| line.contains("EV-39"))
    });
    String::from_utf8_lossy(&term.raw()).into_owned()
}

/// 斷言：畫面有事件，且沒有棄用警告。
fn subscribed_no_warning(term: &mut Term) {
    let raw = wait_events(term);
    assert!(
        raw.contains(EVENT_MARK),
        "應有訂閱事件出現在畫面上"
    );
    assert!(
        !raw.contains(DEPRECATED),
        "不應有棄用警告：\n{}",
        raw
    );
}

#[test]
fn t1_no_env_no_settings_no_subscription() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![]);
    let term = start(&sb, port, &[], &[]);
    ready(&term);
    trigger(&sb);
    quiet(&term);
}

#[test]
fn t2_env_var_1_subscribed() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    let (_stub, port) = Stub::start(vec![]);
    let mut term = start(
        &sb,
        port,
        &[],
        &[("CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS", "1")],
    );
    trigger(&sb);
    subscribed_no_warning(&mut term);
}

#[test]
fn t3_user_settings_env_1_subscribed() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}));
    let (_stub, port) = Stub::start(vec![]);
    let mut term = start(&sb, port, &[], &[]);
    trigger(&sb);
    subscribed_no_warning(&mut term);
}

#[test]
fn t4_project_local_settings_env_1_no_subscription() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.claude")).unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.json"),
        json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        sb.path("proj/.claude/settings.local.json"),
        json!({"env": {"CLAUDE_CODE_EXPERIMENTAL_MCP_EVENTS": "1"}}).to_string(),
    )
    .unwrap();
    let (_stub, port) = Stub::start(vec![]);
    let term = start(&sb, port, &[], &[]);
    ready(&term);
    trigger(&sb);
    quiet(&term);
}

#[test]
fn t5_legacy_key_true_subscribed_with_one_warning() {
    crate::isolated::isolated!();
    let sb = Sandbox::new();
    sb.settings(json!({"mcpEventSubscriptions": true}));
    let (_stub, port) = Stub::start(vec![]);
    let mut term = start(&sb, port, &[], &[]);
    trigger(&sb);
    let raw = wait_events(&mut term);
    assert!(
        raw.contains(EVENT_MARK),
        "應有訂閱事件出現在畫面上"
    );
    let count = raw.matches(DEPRECATED).count();
    assert_eq!(
        count,
        1,
        "應恰有一則棄用警告，實際 {count} 則：\n{}",
        raw
    );
}
