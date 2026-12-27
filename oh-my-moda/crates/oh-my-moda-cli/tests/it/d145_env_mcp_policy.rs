//! D-145（REQ-297 FR-297-11、AC-297-10；REQ-115 FR-115-12、REQ-299 FR-299-03）：
//! `deniedMcpServers` 的變數讀啟動環境，伺服器的設定值讀套用後的環境。
#![cfg(unix)]

use crate::d151_support::{http, stdio, Remote, Sandbox};
use serde_json::{json, Value};
use crate::d151_support;

/// 使用者層 `env` 設 `T=file`，並列出三個伺服器：字面 `/shell`、`/file`，以及 `/${T}`。
fn list(sb: &Sandbox, remote: &Remote, rule: &str) -> Vec<&'static str> {
    sb.write("managed.json", &json!({"deniedMcpServers": [{"serverUrl": format!("{}{rule}", remote.base())}]}));
    sb.write("home/.ommd/settings.json", &json!({"env": {"T": "file"}}));
    let url = |path: &str| http(&format!("{}{path}", remote.base()), json!({}));
    sb.user(json!({"shell": url("/shell"), "file": url("/file"), "var": url("/${T}")}));
    let run = sb.list();
    ["shell", "file", "var"].into_iter().filter(|name| run.lists(name)).collect()
}

/// 規則展開成啟動環境的值；伺服器 `/${T}` 展開成設定檔的值。
#[test]
fn rules_use_the_launch_environment() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("T", "shell");
    assert_eq!(list(&sb, &remote, "/${T}"), ["file", "var"]);
}

/// 伺服器實際連線與政策比對用同一份展開結果。
#[test]
fn servers_use_the_settings_value() {
    let remote = Remote::start();
    let sb = Sandbox::new().var("T", "shell");
    assert_eq!(list(&sb, &remote, "/file"), ["shell"]);
}

/// 啟動環境沒有 `T`：使用者層只在規則沒有預設值時補值（FR-115-12），不因套用而變成「已設定」。
#[test]
fn user_env_only_fills_in_for_rules() {
    let remote = Remote::start();
    let sb = Sandbox::new();
    assert_eq!(list(&sb, &remote, "/${T}"), ["shell"]);
    assert_eq!(list(&sb, &remote, "/${T:-shell}"), ["file", "var"]);
}

/// `--settings` 的 `env` 不供規則使用，但伺服器會收到。
#[test]
fn custom_env_does_not_reach_rules() {
    let remote = Remote::start();
    let sb = Sandbox::new();
    list(&sb, &remote, "/${T}");
    sb.write("home/.ommd/settings.json", &json!({}));
    sb.write("custom.json", &json!({"env": {"T": "file"}}));
    let custom = sb.path("custom.json").display().to_string();
    let run = sb.run(&["--settings", &custom, "mcp", "list"]);
    for name in ["shell", "file", "var"] {
        assert!(run.lists(name), "{name}：{}", run.stdout);
    }
    assert!(remote.take().iter().filter(|r| r.target == "/file").count() >= 2, "`/${{T}}` 應連到設定檔的值");
}

#[test]
fn session_servers_receive_the_settings_value() {
    let sb = Sandbox::new().var("T", "shell");
    sb.write("home/.ommd/settings.json", &json!({"env": {"T": "file"}}));
    let mut denied: Vec<Value> = vec![json!("python3")];
    denied.extend(stdio("RULE", &["${T}"], json!({}))["args"].as_array().unwrap().clone());
    sb.write("managed.json", &json!({"deniedMcpServers": [{"serverCommand": denied}]}));
    let servers = json!({
        "lit": stdio("RULE", &["shell"], json!({})),
        "var": stdio("OPEN", &["${T}"], json!({})),
    });
    sb.write("flag.json", &json!({"mcpServers": servers}));
    let flag = sb.path("flag.json").display().to_string();
    sb.print(&["--mcp-config", &flag], &[]);
    assert!(!sb.started("RULE"), "規則以啟動環境展開，應擋下 lit");
    let (argv, env) = sb.take("OPEN");
    assert_eq!(argv.last().map(String::as_str), Some("file"));
    assert_eq!(env["T"], "file");
}
