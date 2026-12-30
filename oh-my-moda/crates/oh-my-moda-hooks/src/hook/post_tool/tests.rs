use super::*;
use oh_my_moda_config::settings::HookOnFailure;

fn hook(block: bool) -> HookCommand {
    let on_failure = if block { "block" } else { "continue" };
    let hook: HookCommand =
        serde_json::from_value(json!({"type": "command", "command": "check", "onFailure": on_failure})).unwrap();
    assert_eq!(hook.on_failure == HookOnFailure::Block, block);
    hook
}

fn context(event: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": "CTX"}})
}

fn exited(code: i32, stdout: &Value) -> HookOutcome {
    let (stdout, stderr) = (stdout.to_string(), "ERR".to_string());
    match code {
        0 => HookOutcome::Success { stdout },
        2 => HookOutcome::Exit2 { stdout, stderr },
        code => HookOutcome::Exited { code: Some(code), stdout, stderr },
    }
}

#[test]
fn sa346_exit_2_reports_stderr_unless_the_output_blocks() {
    let reasons = |stdout: Value| judge(SUCCESS, &hook(false), exited(2, &stdout)).outcome.reasons;
    assert_eq!(reasons(json!("text")), ["ERR"]);
    assert_eq!(reasons(json!({"decision": "block", "reason": "RB"})), ["RB"]);
    assert_eq!(reasons(json!({"decision": "zzz"})), ["ERR"]);
    let silent = HookOutcome::Exit2 { stdout: context(SUCCESS).to_string(), stderr: " ".into() };
    let outcome = judge(SUCCESS, &hook(false), silent).outcome;
    assert_eq!((outcome.reasons, outcome.contexts), (vec!["No stderr output".to_string()], vec!["CTX".to_string()]));
}

#[test]
fn sa346_other_exit_codes_keep_valid_output() {
    let block = json!({"decision": "block", "reason": "RB"});
    for on_failure in [false, true] {
        let verdict = judge(SUCCESS, &hook(on_failure), exited(1, &block));
        assert_eq!((verdict.outcome.reasons, verdict.failure), (vec!["RB".to_string()], None));
        assert!(judge(SUCCESS, &hook(on_failure), exited(1, &json!({"continue": false}))).outcome.end);
    }
    let kept = judge(SUCCESS, &hook(false), exited(1, &context(SUCCESS)));
    assert_eq!((kept.outcome.contexts, kept.failure), (vec!["CTX".to_string()], None));
    let failed = judge(SUCCESS, &hook(true), exited(1, &context(SUCCESS)));
    assert_eq!(failed.outcome.contexts, Vec::<String>::new());
    assert_eq!(failed.outcome.reasons, ["[check]: failed; blocking because onFailure is \"block\"\nERR"]);
}

#[test]
fn sa346_failures_reach_the_model_only_with_on_failure_block() {
    let outcomes = || {
        [
            exited(1, &json!({})),
            exited(0, &json!({"continue": "no"})),
            HookOutcome::Failed { code: None, stderr: "spawn".into() },
            HookOutcome::Exited { code: None, stdout: context(SUCCESS).to_string(), stderr: String::new() },
            HookOutcome::TimedOut(Duration::from_secs(1)),
        ]
    };
    for outcome in outcomes() {
        let verdict = judge(SUCCESS, &hook(false), outcome);
        assert_eq!(verdict.outcome, StopOutcome::default());
        assert!(verdict.failure.is_some());
    }
    for outcome in outcomes() {
        let verdict = judge(FAILURE, &hook(true), outcome);
        assert!(verdict.outcome.reasons[0].contains("blocking because onFailure is \"block\""), "{verdict:?}");
        assert_eq!(verdict.failure, None);
    }
}

#[test]
fn sa346_contexts_need_the_name_of_the_event() {
    for (event, other) in [(SUCCESS, FAILURE), (FAILURE, SUCCESS)] {
        assert_eq!(judge(event, &hook(false), exited(0, &context(event))).outcome.contexts, ["CTX"]);
        assert_eq!(judge(event, &hook(false), exited(0, &context(other))).outcome, StopOutcome::default());
    }
}

#[test]
fn sa346_ignored_output_is_warned_about() {
    let warn = |event: &str, stdout: &str| warning(event, &hook(false), stdout);
    let replaced = json!({"hookSpecificOutput": {"hookEventName": SUCCESS, "updatedToolOutput": "x"}}).to_string();
    assert!(warn(SUCCESS, &replaced).unwrap().contains("updatedToolOutput is not supported by ommd yet"));
    assert!(warn(SUCCESS, "note {\"decision\":\"block\"}").unwrap().contains("is ignored"));
    assert_eq!(warn(FAILURE, &replaced), None);
    assert_eq!(warn(SUCCESS, &context(SUCCESS).to_string()), None);
    assert_eq!(warn(SUCCESS, "plain text"), None);
}

#[test]
fn sa346_payload_has_only_known_fields() {
    let (input, response) = (json!({"command": "ls"}), json!({"stdout": "x"}));
    let call = |result| FinishedTool { name: "bash", input: &input, id: "t1", duration: Duration::from_millis(7), result };
    let bare = PostToolSession { session_id: "s", cwd: "/w", permission_mode: "default", ..Default::default() };
    assert_eq!(
        payload(SUCCESS, "Bash", bare, call(Ok(&response))),
        json!({"hook_event_name": "PostToolUse", "session_id": "s", "cwd": "/w", "permission_mode": "default",
            "tool_name": "Bash", "tool_input": {"command": "ls"}, "tool_use_id": "t1", "duration_ms": 7,
            "tool_response": {"stdout": "x"}})
    );
    let full = PostToolSession {
        scratchpad_dir: Some(Path::new("/s")),
        transcript_path: Some(Path::new("/t")),
        agent: Some(("a1", "general-purpose")),
        ..bare
    };
    let failed = payload(FAILURE, "Bash", full, call(Err("Exit code 3")));
    let want = [("scratchpad_dir", "/s"), ("transcript_path", "/t"), ("agent_id", "a1"), ("agent_type", "general-purpose"), ("error", "Exit code 3")];
    for (key, value) in want {
        assert_eq!(failed[key], value, "{failed}");
    }
    assert_eq!(failed["is_interrupt"], false);
    assert!(failed.get("tool_response").is_none(), "{failed}");
}
