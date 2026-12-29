//! SA-316：`allowedMcpServers` 白名單（REQ-295）。使用者層有 `bad`、`ok` 兩個 stdio 伺服器。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{Sandbox, Ui};
use serde_json::json;

/// 會話啟動了哪些伺服器：（bad，ok）。
fn started(sandbox: &Sandbox, args: &[&str]) -> (bool, bool) {
    let run = sandbox.session(Ui::Print, args);
    let result = (sandbox.took("bad"), sandbox.took("ok"));
    let has = |tag: &str| run.mcp_tools.iter().any(|t| t.starts_with(&format!("mcp__{tag}__")));
    assert_eq!((has("bad"), has("ok")), result, "工具註冊須與啟動一致：{}", run.stderr);
    result
}

#[test]
fn only_listed_servers_start() {
    let sandbox = Sandbox::new();
    for (managed, expected) in [
        (json!({}), (true, true)),
        (json!({"allowedMcpServers": []}), (false, false)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}]}), (false, true)),
        (json!({"allowedMcpServers": [{"serverName": "ok"}, {"serverName": "bad"}], "deniedMcpServers": [{"serverName": "bad"}]}), (false, true)),
    ] {
        sandbox.put("managed.json", &managed);
        assert_eq!(started(&sandbox, &[]), expected, "{managed}");
    }
}

#[test]
fn mcp_config_cannot_bypass_the_list() {
    let sandbox = Sandbox::without_servers();
    sandbox.put("managed.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("mcp.json", json!({"mcpServers": {"bad": sandbox.server("bad"), "ok": sandbox.server("ok")}}));
    let config = sandbox.path("mcp.json");
    assert_eq!(started(&sandbox, &["--mcp-config", &config, "--strict-mcp-config"]), (false, true));
}

#[test]
fn untrusted_project_cannot_widen_the_list() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({}));
    sandbox.put("home/.ommd/settings.json", json!({"allowedMcpServers": [{"serverName": "ok"}]}));
    sandbox.put("proj/.claude/settings.json", json!({"allowedMcpServers": [{"serverName": "bad"}]}));
    assert_eq!(started(&sandbox, &[]), (false, true));
    assert_eq!(started(&sandbox, &["--trust-workspace"]), (true, true));
}

#[test]
fn malformed_list_is_an_error() {
    let sandbox = Sandbox::new();
    sandbox.put("managed.json", json!({"allowedMcpServers": ["ok"]}));
    let out = sandbox.cli(&["-p", "go"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("allowedMcpServers[0]") && stderr.contains("managed.json"), "{stderr}");
    assert!(!sandbox.took("ok"));
}
