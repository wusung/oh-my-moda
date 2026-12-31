use super::*;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

struct DummyModel;
#[async_trait::async_trait]
impl oh_my_moda_model::traits::Model for DummyModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<oh_my_moda_model::traits::Generation, anyhow::Error> {
        Ok(oh_my_moda_model::traits::Generation {
            thinking: Vec::new(),
            usage: None,
            text: "".into(),
            tool_calls: Vec::new(),
        })
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<Value>>,
    ) -> Result<std::pin::Pin<Box<dyn futures::Stream<Item = Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty::<Result<oh_my_moda_model::traits::GenerationChunk, anyhow::Error>>()))
    }
}

fn make_loop(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    subagent: bool,
    headless: bool,
    allow: Vec<String>,
    deny: Vec<String>,
) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.prompts = prompts;
    settings.permissions.headless = headless;
    settings.permissions.allow = allow;
    settings.permissions.deny = deny;
    let mut loop_ = AgenticLoop::new(Arc::new(DummyModel), HashMap::new(), Arc::new(settings));
    loop_.is_subagent = subagent;
    loop_
}

#[test]
fn subagent_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, true, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Only the main session can subscribe to MCP events.");
}

#[test]
fn subagent_listing_not_gated() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, true, false, vec![], vec![]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty("McpEvents", &json!({"server": "ci"}), PermissionMode::Manual, true)
        .is_none());
}

#[test]
fn bypass_permissions_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::BypassPermissions,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Claude cannot subscribe to MCP events in bypassPermissions mode");
}

#[test]
fn bypass_permissions_listing_not_gated() {
    let loop_ = make_loop(PermissionMode::BypassPermissions, PermissionPrompts::Deny, false, false, vec![], vec![]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty("McpEvents", &json!({"server": "ci"}), PermissionMode::BypassPermissions, true)
        .is_none());
}

#[test]
fn dont_ask_denied() {
    let loop_ = make_loop(PermissionMode::DontAsk, PermissionPrompts::User, false, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::DontAsk,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn headless_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, true, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn prompts_deny_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::Deny, false, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn non_tty_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            false,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn interactive_manual_proceeds() {
    // 對照：有人可核准，沒有 deny 規則，交給一般核准流程（會詢問，不在此處拒絕）。
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec![]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .is_none());
}

#[test]
fn server_denied_blocks() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec!["mcp__ci".to_string()]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "A permission rule blocks the MCP server");
}

#[test]
fn server_denied_blocks_glob() {
    let loop_ = make_loop(
        PermissionMode::Manual,
        PermissionPrompts::User,
        false,
        false,
        vec![],
        vec!["mcp__ci__*".to_string()],
    );
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "A permission rule blocks the MCP server");
}

#[test]
fn server_denied_blocks_star() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec!["*".to_string()]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "A permission rule blocks the MCP server");
}

#[test]
fn server_not_denied_proceeds() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec!["mcp__other".to_string()]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .is_none());
}

#[test]
fn mcp_full_tool_name_event_rule_does_not_block_server() {
    // `mcp__ci__events` 只是禁一個叫 events 的工具，不算擋下伺服器。
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![], vec!["mcp__ci__events".to_string()]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .is_none());
}

#[test]
fn mcp_tool_rule_does_not_block_server() {
    // `mcp__ci__some_tool` 只禁一個工具，不擋伺服器。
    let loop_ = make_loop(
        PermissionMode::Manual,
        PermissionPrompts::User,
        false,
        false,
        vec![],
        vec!["mcp__ci__some_tool".to_string()],
    );
    assert!(loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .is_none());
}

#[test]
fn allow_rule_mcp_events_cannot_exempt_from_gate() {
    // allow 規則列了 McpEvents 仍不能免除 event_gate 的四條拒絕：有 deny 規則時照樣擋。
    let loop_ = make_loop(
        PermissionMode::Manual,
        PermissionPrompts::User,
        false,
        false,
        vec!["McpEvents".to_string()],
        vec!["mcp__ci".to_string()],
    );
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "A permission rule blocks the MCP server");
}

#[test]
fn hook_allow_cannot_exempt_from_gate() {
    // event_gate 不處理 hook：沒有人可核准時，即使有 hook allow 也拒絕。
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::Deny, false, false, vec![], vec![]);
    let msg = loop_
        .mcp_event_subscription_denial_with_tty(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
            true,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn listing_not_gated() {
    let loop_ = make_loop(PermissionMode::BypassPermissions, PermissionPrompts::Deny, false, false, vec![], vec![]);
    assert!(loop_
        .mcp_event_subscription_denial_with_tty("McpEvents", &json!({"server": "ci"}), PermissionMode::BypassPermissions, true)
        .is_none());
    assert!(loop_
        .mcp_event_subscription_denial_with_tty("OtherTool", &json!({"event": "x"}), PermissionMode::Manual, true)
        .is_none());
}
