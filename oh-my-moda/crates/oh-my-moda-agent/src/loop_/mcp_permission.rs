//! FR-266／SA-272 參數級規則與 SA-305 FR-287-09 共用同一套 MCP 工具名比對：
//! 權限閘門對已註冊的 `mcp__<server>__<tool>` 工具以 `mcp_rules` 評估。
use super::*;
use crate::tool::mcp_tool::{McpHub, McpServerTool};
use crate::tool::Tool;
use oh_my_moda_config::mcp::McpConfig;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

const NAME: &str = "mcp__github__create_pull_request";

/// Loop whose tool table holds one MCP tool `mcp__github__create_pull_request`.
fn loop_with_mcp_tool(settings: Settings) -> AgenticLoop {
    let settings = Arc::new(settings);
    let cfg = McpConfig::from_str(r#"{"mcpServers":{"github":{"command":"ommd-test-no-such-mcp-command"}}}"#).unwrap();
    let hub = McpHub::new(settings.clone(), cfg, false, false);
    let tool = McpServerTool::from_listing(&hub, "github", &json!({"name": "create_pull_request"})).unwrap();
    let mut tools: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    tools.insert(NAME.to_string(), Arc::new(tool));
    let model = oh_my_moda_model::anthropic::AnthropicModel::new("http://127.0.0.1:9".into(), None, "m".into());
    AgenticLoop::new(Arc::new(model), tools, settings)
}

fn settings(mode: PermissionMode, deny: &[&str], ask: &[&str]) -> Settings {
    let mut s = Settings::default();
    s.permissions.mode = mode;
    s.permissions.prompts = PermissionPrompts::Deny;
    s.permissions.deny = deny.iter().map(|r| r.to_string()).collect();
    s.permissions.ask = ask.iter().map(|r| r.to_string()).collect();
    s
}

fn args(repo: &str) -> Value {
    json!({"repo": repo, "title": "hi"})
}

const RULE: &str = "mcp__github__create_pull_request(repo:acme*)";

#[tokio::test]
async fn parameter_level_deny_blocks_call() {
    let l = loop_with_mcp_tool(settings(PermissionMode::DontAsk, &[RULE], &[]));
    assert!(matches!(l.permission_gate(NAME, &args("acme-org")).await, ToolPermission::Deny(_)));
}

#[tokio::test]
async fn parameter_level_deny_blocks_in_bypass_permissions() {
    // BypassPermissions 下 deny 規則仍須生效（FR-153-05 / AC-266-01）。
    let l = loop_with_mcp_tool(settings(PermissionMode::BypassPermissions, &[RULE], &[]));
    assert!(matches!(l.permission_gate(NAME, &args("acme-org")).await, ToolPermission::Deny(_)));
}

#[tokio::test]
async fn parameter_level_deny_non_matching_param_allows() {
    let l = loop_with_mcp_tool(settings(PermissionMode::BypassPermissions, &[RULE], &[]));
    assert!(matches!(l.permission_gate(NAME, &args("other-org")).await, ToolPermission::Allow));
}

#[tokio::test]
async fn parameter_level_ask_denies_in_non_interactive() {
    // FR-266-02 / AC-266-02：ask 規則命中時非互動預設拒絕，理由含規則原文。
    let l = loop_with_mcp_tool(settings(PermissionMode::BypassPermissions, &[], &[RULE]));
    match l.permission_gate(NAME, &args("acme-org")).await {
        ToolPermission::Deny(reason) => assert!(reason.contains(RULE), "{reason}"),
        _ => panic!("ask rule in non-interactive should deny"),
    }
    assert!(matches!(l.permission_gate(NAME, &args("other-org")).await, ToolPermission::Allow));
}

#[tokio::test]
async fn server_level_deny_and_unanchored_allow() {
    // FR-287-09：deny mcp__github 涵蓋整個 server；allow mcp__* 不放行。
    let l = loop_with_mcp_tool(settings(PermissionMode::DontAsk, &["mcp__github"], &[]));
    assert!(matches!(l.permission_gate(NAME, &args("x")).await, ToolPermission::Deny(_)));
    let mut s = settings(PermissionMode::Manual, &[], &[]);
    s.permissions.allow = vec!["mcp__*".into()];
    let l = loop_with_mcp_tool(s);
    assert!(!matches!(l.permission_gate(NAME, &args("x")).await, ToolPermission::Allow), "unanchored allow glob must not auto-approve");
    let mut s = settings(PermissionMode::Manual, &[], &[]);
    s.permissions.allow = vec!["mcp__github__*".into()];
    let l = loop_with_mcp_tool(s);
    assert!(matches!(l.permission_gate(NAME, &args("x")).await, ToolPermission::Allow));
}
