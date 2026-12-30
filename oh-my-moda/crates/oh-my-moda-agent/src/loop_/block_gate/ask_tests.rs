//! 哪些命令可以在回合結束後詢問（SA-336 批次 2b）。

use super::*;
use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_model::anthropic::AnthropicModel;

/// 詢問已啟用、回合進行中的主會話。
fn session(change: impl FnOnce(&mut Settings)) -> AgenticLoop {
    let mut settings = Settings::default();
    settings.sandbox.enabled = true;
    settings.permissions.prompts = PermissionPrompts::User;
    change(&mut settings);
    let model = Arc::new(AnthropicModel::new("http://127.0.0.1:9".to_string(), None, "stub".to_string()));
    let agent = AgenticLoop::new(model, Default::default(), Arc::new(settings));
    agent.session_rules.asks.enable();
    agent.session_rules.asks.begin_turn();
    agent
}

fn asks(agent: &AgenticLoop, tool: &str) -> bool {
    agent.network_consent(tool).ticket.is_some()
}

#[test]
fn only_bash_of_an_interactive_main_session_can_ask() {
    let main = session(|_| {});
    assert!(asks(&main, "bash"), "對照：主會話的 Bash");
    assert!(!asks(&main, "read"));
    let mut sub = session(|_| {});
    sub.is_subagent = true;
    assert!(!asks(&sub, "bash"), "子代理");
    assert!(!asks(&session(|s| s.permissions.headless = true), "bash"), "-p");
    assert!(!asks(&session(|s| s.permissions.prompts = PermissionPrompts::Deny), "bash"), "--permission-prompts none");
    assert!(!asks(&session(|s| s.sandbox.enabled = false), "bash"), "沒有沙箱");
}

/// 遠端會話等自行建立的迴圈沒有啟用詢問：不登記，也就不會在伺服器的終端機顯示。
#[test]
fn a_loop_without_an_interactive_screen_never_asks() {
    let mut agent = session(|_| {});
    agent.session_rules = Default::default();
    agent.session_rules.asks.begin_turn();
    assert!(!asks(&agent, "bash"));
}

/// 子代理不能詢問，但沿用使用者已同意的主機。
#[test]
fn subagents_use_what_the_user_already_allowed() {
    let mut sub = session(|_| {});
    sub.is_subagent = true;
    sub.session_rules.add("SandboxNetworkAccess(domain:a.test)");
    assert_eq!(sub.network_consent("bash").granted, ["a.test"]);
}
