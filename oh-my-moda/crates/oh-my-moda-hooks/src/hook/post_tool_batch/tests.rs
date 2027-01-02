use super::{failed, judge, payload, PostToolBatchInput};
use crate::hook::HookOutcome;
use serde_json::{json, Value};

fn sample_input() -> PostToolBatchInput<'static> {
    PostToolBatchInput {
        session_id: "sess",
        cwd: "/tmp",
        scratchpad_dir: None,
        transcript_path: None,
        permission_mode: "auto",
        agent: None,
        tool_calls: vec![],
    }
}

#[test]
fn payload_includes_required_fields() {
    let input = sample_input();
    let out = payload(&input);
    assert_eq!(out["hook_event_name"], "PostToolBatch");
    assert_eq!(out["session_id"], "sess");
    assert_eq!(out["cwd"], "/tmp");
    assert_eq!(out["permission_mode"], "auto");
    assert_eq!(out["tool_calls"], json!([]));
}

#[test]
fn payload_includes_tool_calls() {
    let mut input = sample_input();
    let tool_input = json!({"path": "/tmp/x"});
    let tool_response = json!("ok");
    input.tool_calls = vec![super::FinishedToolCall {
        tool_name: "Write".to_string(),
        tool_input: tool_input,
        tool_use_id: "call_1".to_string(),
        tool_response: tool_response,
    }];
    let out = payload(&input);
    assert_eq!(out["tool_calls"][0]["tool_name"], "Write");
    assert_eq!(out["tool_calls"][0]["tool_use_id"], "call_1");
}

#[test]
fn judge_success_returns_no_stop() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"continue":true}"#.to_string(),
    };
    let v = judge(outcome);
    assert!(!v.end);
    assert_eq!(v.failure, None);
}

#[test]
fn judge_continue_false_ends_turn() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"continue":false}"#.to_string(),
    };
    let v = judge(outcome);
    assert!(v.end);
}

#[test]
fn judge_decision_block_reasons() {
    let outcome = HookOutcome::Success {
        stdout: r#"{"decision":"block","reason":"RB"}"#.to_string(),
    };
    let v = judge(outcome);
    assert!(!v.end);
    assert_eq!(v.reasons, vec!["RB".to_string()]);
}

#[test]
fn judge_exit_2_adds_reason() {
    let outcome = HookOutcome::Exit2 {
        stdout: r#"{"decision":"block"}"#.to_string(),
        stderr: "stderr text".to_string(),
    };
    let v = judge(outcome);
    assert!(!v.reasons.is_empty());
}

#[test]
fn judge_failed_returns_failure() {
    let outcome = HookOutcome::Failed {
        code: Some(1),
        stderr: "boom".to_string(),
    };
    let v = judge(outcome);
    assert!(v.failure.is_some());
}

#[test]
fn failed_creates_failure_verdict() {
    let v = failed(Some(2), "stderr text".to_string());
    assert!(v.failure.is_some());
    assert!(v.contexts.is_empty());
}

#[test]
fn input_default_has_empty_tool_calls() {
    let input = PostToolBatchInput::default();
    assert!(input.tool_calls.is_empty());
    assert_eq!(input.permission_mode, "");
}
