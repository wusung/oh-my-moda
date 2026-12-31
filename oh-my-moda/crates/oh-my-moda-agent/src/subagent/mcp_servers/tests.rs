use super::*;
use crate::subagent::AgentType;
use crate::subagent::definitions::{AgentsLoad, load_agents};
use oh_my_moda_config::denied_mcp::SettingsLayer;
use oh_my_moda_config::settings::Settings;
use serde_json::json;

const SECRET: &str = "FAKE-SECRET-VALUE-1234567890";

fn names(mcp: &AgentMcp) -> Vec<&str> {
    mcp.inline.servers.keys().map(String::as_str).collect()
}

#[test]
fn references_and_inline_servers_are_read() {
    let value = json!(["main", {"one": {"command": "a"}, "two": {"type": "http", "url": "http://127.0.0.1:1/mcp"}}, {"three": {"command": "b"}}]);
    let (mcp, warnings) = parse(&value, "/p/a.md");
    assert_eq!(mcp.refs, ["main"]);
    assert_eq!(names(&mcp), ["one", "three", "two"]);
    assert!(warnings.is_empty() && !mcp.from_flag, "{warnings:?}");
}

/// 無效的項目各有一則警告，其他項目照常；警告不含設定內容。
#[test]
fn invalid_entries_are_skipped_without_showing_their_content() {
    let value = json!([
        7,
        {"types": {"command": "a", "args": SECRET}},
        {"empty": {"env": {"TOKEN": SECRET}}},
        {"scalar": SECRET},
        {"good": {"command": "a", "env": {"TOKEN": SECRET}}},
    ]);
    let (mcp, warnings) = parse(&value, "/p/a.md");
    assert_eq!(names(&mcp), ["good"]);
    assert_eq!(warnings.len(), 4, "{warnings:?}");
    for name in ["types", "empty", "scalar"] {
        assert_eq!(warnings.iter().filter(|w| w.contains(&format!("'{name}'"))).count(), 1, "{warnings:?}");
    }
    assert!(warnings.iter().all(|w| w.contains("/p/a.md") && !w.contains(SECRET)), "{warnings:?}");
}

#[test]
fn a_map_is_not_accepted() {
    let (mcp, warnings) = parse(&json!({"one": {"command": SECRET}}), "/p/a.md");
    assert!(mcp.inline.servers.is_empty() && warnings.len() == 1);
    assert!(warnings[0].contains("必須是陣列") && !warnings[0].contains(SECRET), "{warnings:?}");
}

/// 以 `--agents` 載入一個代理。
fn from_flag(json: Value) -> AgentType {
    let (AgentsLoad::Loaded(mut agents) | AgentsLoad::Deprecated(mut agents)) = load_agents(&json.to_string(), false, false) else {
        panic!("{json}")
    };
    agents.remove(0)
}

fn from_file(json: Value) -> AgentType {
    let mut agent = from_flag(json);
    agent.mcp.from_flag = false;
    agent
}

fn servers() -> Value {
    json!([{"srv": {"command": "/opt/tool", "env": {"TOKEN": SECRET}}}, {"bad": {}}])
}

/// 兩種 `--agents` 格式都讀取 `mcpServers`，解析警告由 `gate` 回傳一次。
#[test]
fn both_flag_formats_are_read_and_their_warnings_returned_once() {
    let new = json!({"zt": {"description": "d", "prompt": "p", "mcpServers": servers()}});
    let old = json!([{"name": "zt", "description": "d", "prompt": "p", "mcpServers": servers()}]);
    for json in [new, old] {
        let agent = from_flag(json.clone());
        assert!(agent.mcp.from_flag && names(&agent.mcp) == ["srv"], "{json}");
        let manager = SubagentManager::new(Settings::default());
        manager.register_agent_type(agent);
        let warnings = gate(&manager, &policy());
        assert!(warnings.len() == 1 && warnings[0].contains("'bad'") && warnings[0].contains("zt"), "{warnings:?}");
        assert!(gate(&manager, &policy()).is_empty());
    }
}

fn policy() -> Policy {
    Policy { strict: false, bare: false, restricted: false, denied: Some(DeniedMcpServers::default()) }
}

fn denied(name: &str) -> Option<DeniedMcpServers> {
    let value = json!({"deniedMcpServers": [{"serverName": name}]});
    let layer = SettingsLayer { layer: "managed".into(), path: "/cfg/managed.json".into(), value };
    Some(DeniedMcpServers::from_layers(&[layer]).unwrap())
}

/// (代理檔的伺服器有沒有留下, `--agents` 的伺服器有沒有留下, 警告)
fn gated(policy: Policy) -> (bool, bool, Vec<String>) {
    let manager = SubagentManager::new(Settings::default());
    let define = |name: &str| json!({name: {"description": "d", "prompt": "p", "mcpServers": [{"srv": {"command": "/opt/tool", "env": {"TOKEN": SECRET}}}]}});
    manager.register_agent_type(from_file(define("file")));
    manager.register_agent_type(from_flag(define("flag")));
    let builtin = |m: &SubagentManager| m.list_agent_types().iter().filter(|a| a.is_builtin).count();
    let before = builtin(&manager);
    let warnings = gate(&manager, &policy);
    assert!(before > 0 && builtin(&manager) == before);
    assert!(warnings.iter().all(|w| w.contains("srv") && !w.contains(SECRET)), "{warnings:?}");
    let kept = |name: &str| {
        let agent = manager.list_agent_types().into_iter().find(|a| a.name == name).unwrap();
        assert_eq!(agent.mcp.restricted, policy.restricted);
        !agent.mcp.inline.servers.is_empty()
    };
    (kept("file"), kept("flag"), warnings)
}

/// `--agents` 的定義含 `hooks.Stop` 時，`gate` 回傳該警告（SA-392，與 mcp.warnings 並列）。
#[test]
fn gate_returns_hooks_stop_warning() {
    let json = json!({"zt": {"description": "d", "prompt": "p", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "echo x"}]}]}}});
    let agent = from_flag(json);
    assert!(
        agent.hooks.warnings.iter().any(|w| w.contains("hooks.Stop 目前不會執行")),
        "{:?}",
        agent.hooks.warnings
    );
    let manager = SubagentManager::new(Settings::default());
    manager.register_agent_type(agent);
    let warnings = gate(&manager, &policy());
    assert!(
        warnings.iter().any(|w| w.contains("hooks.Stop 目前不會執行")),
        "{warnings:?}"
    );
}

/// `--agents` 的 `hooks.Stop: []` 不應產生任何警告（SA-392）。
#[test]
fn gate_agents_stop_empty_no_warning() {
    let json = json!({"zt": {"description": "d", "prompt": "p", "hooks": {"Stop": []}}});
    let agent = from_flag(json);
    assert!(agent.hooks.warnings.is_empty(), "{:?}", agent.hooks.warnings);
    let manager = SubagentManager::new(Settings::default());
    manager.register_agent_type(agent);
    let warnings = gate(&manager, &policy());
    assert!(warnings.is_empty(), "{warnings:?}");
}

/// `--agents` 同時有 hook 錯誤與另一欄位錯誤時，兩個都列出（SA-392，validate_hooks 與欄位檢查並存）。
#[test]
fn agents_hook_error_and_field_error_both_listed() {
    let json = json!({"zt": {"description": "d", "prompt": "p", "hooks": "not-an-object", "tools": [1]}});
    match load_agents(&json.to_string(), false, false) {
        AgentsLoad::Failed(e) => {
            let rendered = e.render();
            assert!(rendered.contains("hooks"), "{rendered}");
            assert!(rendered.contains("tools"), "{rendered}");
        }
        other => panic!("expected failed"),
    }
}

#[test]
fn policies_remove_servers() {
    assert_eq!(gated(policy()), (true, true, vec![]));
    assert_eq!(gated(Policy { restricted: true, ..policy() }), (true, true, vec![]));
    assert_eq!(gated(Policy { denied: denied("other"), ..policy() }), (true, true, vec![]));

    let (file, flag, warnings) = gated(Policy { strict: true, ..policy() });
    assert!(!file && flag && warnings.len() == 1, "{warnings:?}");
    assert!(warnings[0].contains("--strict-mcp-config") && warnings[0].contains("file"), "{warnings:?}");

    for (policy, reason) in [
        (Policy { bare: true, ..policy() }, "--bare"),
        (Policy { denied: denied("srv"), ..policy() }, "MCP 政策"),
        (Policy { denied: None, ..policy() }, "設定檔無法解析"),
    ] {
        let (file, flag, warnings) = gated(policy);
        assert!(!file && !flag && warnings.len() == 2, "{reason}: {warnings:?}");
        assert!(warnings.iter().all(|w| w.contains(reason)), "{reason}: {warnings:?}");
    }
}
