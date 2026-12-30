use super::super::loop_guard::LoopGuard;
use super::*;
use crate::denials::Denials;
use crate::tool::bash::BashTool;
use crate::tool::Tool;
use async_trait::async_trait;
use futures::stream::Stream;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, GenerationChunk, Model};
use serde_json::Value;
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

struct NoModel;

#[async_trait]
impl Model for NoModel {
    async fn generate(&self, _: &str, _: Option<Vec<serde_json::Value>>) -> Result<Generation, anyhow::Error> {
        anyhow::bail!("not expected")
    }
    async fn stream(
        &self,
        _: &str,
        _: Option<Vec<serde_json::Value>>,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<GenerationChunk, anyhow::Error>> + Send>>, anyhow::Error> {
        anyhow::bail!("not expected")
    }
}

const HOOK_REASON: &str = "hook says ask";

fn deny(text: &str) -> ToolPermission {
    ToolPermission::Deny(text.to_string())
}

fn needs_prompt() -> ToolPermission {
    ToolPermission::NeedsPrompt("why".to_string(), Default::default())
}

fn hook_ask() -> ToolPermission {
    let mut perms = PermissionsSettings::default();
    perms.prompts = PermissionPrompts::User;
    let settings = Settings { permissions: perms, ..Default::default() };
    HookGate::asking(HOOK_REASON).ask_permission(&settings, PermissionPrompts::User, true)
}

/// `-p`：`prompt_tool` 是否有設定。
fn headless(prompt_tool: bool) -> PermissionsSettings {
    let mut perms = PermissionsSettings::default();
    perms.headless = true;
    perms.prompt_tool = prompt_tool.then(|| "mcp__x__y".into());
    perms
}

fn source(permission: &ToolPermission, perms: &PermissionsSettings, local: bool, tty: bool) -> Source {
    classify(permission, &HookGate::asking(HOOK_REASON), perms, local, tty)
}

#[test]
fn a_denial_belongs_to_the_hook_only_when_the_text_is_its_reason() {
    let perms = headless(false);
    assert_eq!(source(&deny(HOOK_REASON), &perms, false, false), Source::Hook);
    assert_eq!(source(&deny("rule"), &perms, false, false), Source::Gate);
    assert_eq!(classify(&deny(HOOK_REASON), &HookGate::default(), &perms, false, false), Source::Gate);
}

#[test]
fn print_mode_depends_on_the_prompt_tool_not_the_terminal() {
    for tty in [true, false] {
        assert_eq!(source(&needs_prompt(), &headless(true), false, tty), Source::User);
        assert_eq!(source(&needs_prompt(), &headless(false), false, tty), Source::Default);
        assert_eq!(source(&hook_ask(), &headless(false), false, tty), Source::Hook);
    }
}

#[test]
fn interactive_mode_depends_on_the_terminal() {
    let perms = PermissionsSettings::default();
    assert_eq!(source(&needs_prompt(), &perms, false, true), Source::User);
    assert_eq!(source(&needs_prompt(), &perms, false, false), Source::Default);
}

#[test]
fn prompts_none_is_never_the_user() {
    let mut perms = headless(true);
    perms.prompts = PermissionPrompts::Deny;
    assert_eq!(source(&needs_prompt(), &perms, false, true), Source::Default);
    perms.headless = false;
    assert_eq!(source(&needs_prompt(), &perms, false, true), Source::Default);
}

#[test]
fn a_local_approver_decides_everything_but_gate_denials() {
    let perms = headless(false);
    for permission in [needs_prompt(), hook_ask(), ToolPermission::Allow, ToolPermission::ClassifierFailed("x".into())] {
        assert_eq!(source(&permission, &perms, true, false), Source::User);
    }
    assert_eq!(source(&deny("rule"), &perms, true, false), Source::Gate);
}

#[test]
fn a_classifier_failure_asks_in_the_terminal_even_with_prompts_none() {
    let mut perms = PermissionsSettings::default();
    perms.prompts = PermissionPrompts::Deny;
    let failed = ToolPermission::ClassifierFailed("x".into());
    assert_eq!(source(&failed, &perms, false, true), Source::User);
    assert_eq!(source(&failed, &perms, false, false), Source::Default);
}

fn denying_loop() -> AgenticLoop {
    let mut settings = Settings::default();
    settings.permissions.prompts = PermissionPrompts::Deny;
    // 沒有註冊的工具不經過權限判定。
    let tools: HashMap<String, Arc<dyn Tool>> = HashMap::from([("bash".to_string(), Arc::new(BashTool::new()) as _)]);
    let mut agentic_loop = AgenticLoop::new(Arc::new(NoModel), tools, Arc::new(settings));
    agentic_loop.session_rules.denials = Denials::recording();
    agentic_loop
}

async fn denied_call(agentic_loop: &mut AgenticLoop) -> String {
    refused(agentic_loop, json!({"command": "touch marker"})).await
}

async fn refused(agentic_loop: &mut AgenticLoop, args: Value) -> String {
    let call = ToolCall { id: "call_1".into(), name: "bash".into(), args };
    let (text, is_error) =
        agentic_loop.process_tool_call(&call, None, None, &mut LoopGuard::new(None), &mut Vec::new(), false).await.unwrap();
    assert!(is_error);
    text
}

/// AC-171-10：沒有事件接收者時，陣列仍有資料。
#[tokio::test]
async fn a_denial_is_listed_without_an_event_sink() {
    let mut agentic_loop = denying_loop();
    assert!(agentic_loop.event_sink.is_none());
    denied_call(&mut agentic_loop).await;
    let expected = json!([{"tool_name": "bash", "tool_use_id": "call_1", "tool_input": {"command": "touch marker"}, "decision_reason_type": "default_deny"}]);
    assert_eq!(Value::from(agentic_loop.session_rules.denials.list()), expected);
}

#[tokio::test]
async fn the_event_carries_the_text_given_to_the_model() {
    let mut agentic_loop = denying_loop();
    let events: Arc<Mutex<Vec<Value>>> = Arc::default();
    let seen = Arc::clone(&events);
    agentic_loop.event_sink = Some(Box::new(move |event| seen.lock().unwrap().push(event)));
    let text = denied_call(&mut agentic_loop).await;
    let events = events.lock().unwrap();
    let denied: Vec<&Value> = events.iter().filter(|e| e["subtype"] == "permission_denied").collect();
    assert_eq!(denied.len(), 1);
    assert_eq!(denied[0]["message"], text);
    assert_eq!((&denied[0]["tool_use_id"], &denied[0]["decision_reason_type"]), (&json!("call_1"), &json!("default_deny")));
}

/// 參數不是有效 JSON 不算權限拒絕；對照：`a_denial_is_listed_without_an_event_sink`。
#[tokio::test]
async fn invalid_arguments_are_not_a_denial() {
    let mut agentic_loop = denying_loop();
    let text = refused(&mut agentic_loop, json!({"_raw_arguments": "{\"command\": "})).await;
    assert!(text.contains("not valid JSON"), "{text}");
    assert!(agentic_loop.session_rules.denials.list().is_empty());
}
