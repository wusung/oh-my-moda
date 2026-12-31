use super::*;
use futures::Stream;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

struct DummyModel;
#[async_trait::async_trait]
impl Model for DummyModel {
    async fn generate(&self, _: &str, _: Option<Vec<Value>>) -> Result<Generation, anyhow::Error> {
        Ok(Generation {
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
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        Ok(Box::pin(futures::stream::empty::<Result<GenerationChunk, anyhow::Error>>()))
    }
}

fn make_loop(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    subagent: bool,
    headless: bool,
    deny: Vec<String>,
) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.mode = mode;
    settings.permissions.prompts = prompts;
    settings.permissions.headless = headless;
    settings.permissions.deny = deny;
    let mut loop_ = AgenticLoop::new(Arc::new(DummyModel), HashMap::new(), Arc::new(settings));
    loop_.is_subagent = subagent;
    loop_
}

#[test]
fn subagent_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, true, false, vec![]);
    let msg = loop_
        .mcp_event_subscription_denial(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
        )
        .unwrap();
    assert_eq!(msg, "Only the main session can subscribe to MCP events.");
}

#[test]
fn bypass_permissions_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, false, vec![]);
    let msg = loop_
        .mcp_event_subscription_denial(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::BypassPermissions,
        )
        .unwrap();
    assert_eq!(msg, "Claude cannot subscribe to MCP events in bypassPermissions mode");
}

#[test]
fn dont_ask_denied() {
    let loop_ = make_loop(PermissionMode::DontAsk, PermissionPrompts::User, false, false, vec![]);
    let msg = loop_
        .mcp_event_subscription_denial(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::DontAsk,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn headless_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::User, false, true, vec![]);
    let msg = loop_
        .mcp_event_subscription_denial(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn prompts_deny_denied() {
    let loop_ = make_loop(PermissionMode::Manual, PermissionPrompts::Deny, false, false, vec![]);
    let msg = loop_
        .mcp_event_subscription_denial(
            "McpEvents",
            &json!({"server": "ci", "event": "build.finished"}),
            PermissionMode::Manual,
        )
        .unwrap();
    assert_eq!(msg, "Only a person can approve an MCP event subscription, and nobody can be asked in this session.");
}

#[test]
fn listing_not_gated() {
    let loop_ = make_loop(PermissionMode::BypassPermissions, PermissionPrompts::Deny, false, false, vec![]);
    assert!(loop_
        .mcp_event_subscription_denial("McpEvents", &json!({"server": "ci"}), PermissionMode::BypassPermissions)
        .is_none());
    assert!(loop_
        .mcp_event_subscription_denial("OtherTool", &json!({"event": "x"}), PermissionMode::Manual)
        .is_none());
}

#[test]
fn server_denied_matches_bare_and_prefixed() {
    assert!(server_is_denied("github", &["mcp__github".to_string()]));
    assert!(server_is_denied("github", &["mcp__github__*".to_string()]));
    assert!(server_is_denied("github", &["mcp__github__create_pull_request".to_string()]));
    assert!(!server_is_denied("github", &["mcp__other".to_string()]));
    assert!(!server_is_denied("github", &["mcp__githubx".to_string()]));
}
