use super::{failed, judge, payload, UserPromptExpansionInput};
use crate::hook::HookOutcome;

fn sample_input() -> UserPromptExpansionInput<'static> {
    UserPromptExpansionInput {
        session_id: "sess",
        cwd: "/tmp",
        paths: Default::default(),
        expansion_type: "slash_command",
        command_name: "test",
        command_args: "--arg",
        command_source: Some("user"),
        prompt: "hello",
    }
}

#[test]
fn payload_includes_required_fields() {
    let input = sample_input();
    let out = payload(&input);
    assert_eq!(out["hook_event_name"], "UserPromptExpansion");
    assert_eq!(out["session_id"], "sess");
    assert_eq!(out["expansion_type"], "slash_command");
    assert_eq!(out["command_name"], "test");
    assert_eq!(out["command_args"], "--arg");
    assert_eq!(out["command_source"], "user");
    assert_eq!(out["prompt"], "hello");
}

#[test]
fn payload_omits_command_source_when_none() {
    let mut input = sample_input();
    input.command_source = None;
    let out = payload(&input);
    assert!(!out.as_object().unwrap().contains_key("command_source"));
}

#[test]
fn judge_block_returns_block_verdict() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"decision":"block","reason":"RB"}"#.to_string(),
    };
    let v = judge(&super::HookCommand::default(), outcome, false);
    assert!(v.block.is_some());
    assert_eq!(v.block.as_deref(), Some("RB"));
}

#[test]
fn judge_continue_allows() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"continue":true}"#.to_string(),
    };
    let v = judge(&super::HookCommand::default(), outcome, false);
    assert_eq!(v.block, None);
}

#[test]
fn judge_exit_2_blocks() {
    let outcome = HookOutcome::Exit2 {
        stdout: "".to_string(),
        stderr: "stderr text".to_string(),
    };
    let v = judge(&super::HookCommand::default(), outcome, false);
    assert!(v.block.is_some());
}

#[test]
fn judge_failed_returns_failure() {
    let outcome = HookOutcome::Failed {
        code: Some(1),
        stderr: "boom".to_string(),
    };
    let v = judge(&super::HookCommand::default(), outcome, false);
    assert!(v.failure.is_some());
}

#[test]
fn failed_without_block_returns_failure() {
    let hook = super::HookCommand::default();
    let v = failed(&hook, super::HookFailure::Failed { code: Some(1), stderr: "boom".to_string() });
    assert_eq!(v.block, None);
    assert!(v.failure.is_some());
}

#[test]
fn input_default() {
    let input = UserPromptExpansionInput::default();
    assert_eq!(input.expansion_type, "");
    assert_eq!(input.command_name, "");
    assert_eq!(input.command_source, None);
}
