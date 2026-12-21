use super::*;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path(tag: &str) -> std::path::PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "ommd-hook-test-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ))
}

fn settings_with_hooks(event: &str, matcher: &str, command: &str) -> Settings {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        event.to_string(),
        vec![oh_my_moda_config::settings::HookMatcher {
            matcher: matcher.to_string(),
            hooks: vec![oh_my_moda_config::settings::HookCommand {
                kind: "command".to_string(),
                command: command.to_string(),
            }],
        }],
    );
    settings
}

#[test]
fn claude_tool_name_maps_known_tools() {
    assert_eq!(claude_tool_name("bash"), "Bash");
    assert_eq!(claude_tool_name("read"), "Read");
    assert_eq!(claude_tool_name("write"), "Write");
    assert_eq!(claude_tool_name("edit"), "Edit");
    assert_eq!(claude_tool_name("glob"), "Glob");
    assert_eq!(claude_tool_name("grep"), "Grep");
    assert_eq!(claude_tool_name("webfetch"), "WebFetch");
    assert_eq!(claude_tool_name("Agent"), "Agent");
    assert_eq!(claude_tool_name("create_subagent"), "create_subagent");
}

#[test]
fn matcher_regex_search_semantics() {
    assert!(matcher_matches("Write|Edit", "Edit"));
    assert!(matcher_matches("Write|Edit", "Write"));
    assert!(!matcher_matches("Write|Edit", "Bash"));
    assert!(matcher_matches("*", "Bash"));
    assert!(matcher_matches("", "Bash"));
    assert!(matcher_matches("Bash", "Bash"));
    assert!(matcher_matches("Bash", "BashExtra")); // search semantics, not full match
    assert!(!matcher_matches("^Bash$", "BashExtra"));
    assert!(!matcher_matches("[invalid", "Bash")); // invalid regex matches nothing
}

#[tokio::test]
async fn pre_tool_use_allows_when_hook_exits_zero_silently() {
    let settings = settings_with_hooks("PreToolUse", "Bash", "exit 0");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp", None)
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Allow);
}

#[tokio::test]
async fn pre_tool_use_denies_on_exit_2_with_stderr_reason() {
    let settings = settings_with_hooks("PreToolUse", "Bash", "echo '已攔截' >&2; exit 2");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({"command": "git stash"}), "sess", "/tmp", None)
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Deny("已攔截".to_string()));
}

#[tokio::test]
async fn pre_tool_use_failure_is_non_blocking_and_reported() {
    // D-075: exit 1, missing script (sh exits 127) and invalid JSON decision.
    for (command, detail) in [
        ("echo 'boom' >&2; exit 1", "exit code 1: boom"),
        ("/nonexistent/d075-hook.sh", "exit code 127"),
        (
            r#"echo '{"hookSpecificOutput":{"permissionDecision":"maybe"}}'"#,
            "permissionDecision \"maybe\"",
        ),
    ] {
        let hooks = Hooks::new(settings_with_hooks("PreToolUse", "Bash", command));
        let outcome = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", None).await;
        assert_eq!(outcome.decision, PreToolUseDecision::Allow, "{command}");
        assert_eq!(outcome.failures.len(), 1, "{command}");
        let notice = &outcome.failures[0];
        assert!(notice.starts_with("PreToolUse:Bash hook failed\n"), "{notice}");
        assert!(notice.contains(detail), "{notice}");
    }
}

/// Paused clock: tokio jumps straight to the 30s deadline while the hook hangs.
#[tokio::test(start_paused = true)]
async fn pre_tool_use_timeout_is_non_blocking() {
    let hooks = Hooks::new(settings_with_hooks("PreToolUse", "Bash", "exec sleep 60"));
    let outcome = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", None).await;
    assert_eq!(outcome.decision, PreToolUseDecision::Allow);
    assert_eq!(outcome.failures.len(), 1);
    assert!(outcome.failures[0].contains("timed out after 30s"), "{:?}", outcome.failures);
}

#[tokio::test]
async fn pre_tool_use_exit_2_after_failed_hook_still_denies() {
    let mut settings = settings_with_hooks("PreToolUse", "Bash", "exit 1");
    let groups = settings.hooks.hooks.get_mut("PreToolUse").unwrap();
    groups[0].hooks.push(oh_my_moda_config::settings::HookCommand {
        kind: "command".to_string(),
        command: "echo guard >&2; exit 2".to_string(),
    });
    let hooks = Hooks::new(settings);
    let outcome = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", None).await;
    assert_eq!(outcome.decision, PreToolUseDecision::Deny("guard".to_string()));
    assert_eq!(outcome.failures.len(), 1);
}

#[tokio::test]
async fn pre_tool_use_denies_on_stdout_deny_json() {
    let script = r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'; exit 0"#;
    let settings = settings_with_hooks("PreToolUse", "Bash", script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({}), "sess", "/tmp", None)
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Deny("nope".to_string()));
}

#[tokio::test]
async fn pre_tool_use_matcher_selects_tools() {
    // Marker file must NOT be created when the matcher does not match.
    let marker = temp_path("matcher-marker");
    let marker_s = marker.to_str().unwrap().to_string();
    let script = format!("touch {marker_s}; exit 2");
    let settings = settings_with_hooks("PreToolUse", "Write|Edit", &script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp", None)
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Allow);
    assert!(!marker.exists(), "hook must not run for non-matching tool");

    // ... and must run for a matching tool.
    let decision = hooks
        .run_pre_tool_use("edit", &json!({}), "sess", "/tmp", None)
        .await
        .decision;
    assert!(matches!(decision, PreToolUseDecision::Deny(_)));
    assert!(marker.exists(), "hook must run for matching tool");
    let _ = std::fs::remove_file(&marker);
}

#[tokio::test]
async fn pre_tool_use_receives_context_json_on_stdin() {
    let captured = temp_path("stdin-capture");
    let captured_s = captured.to_str().unwrap().to_string();
    let settings =
        settings_with_hooks("PreToolUse", "Bash", &format!("cat > {captured_s}; exit 0"));
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use(
            "bash",
            &json!({"command": "echo hi"}),
            "session-123",
            "/some/cwd",
            None,
        )
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Allow);
    let payload: Value =
        serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
    assert_eq!(payload["hook_event_name"], "PreToolUse");
    assert_eq!(payload["tool_name"], "Bash");
    assert_eq!(payload["tool_input"]["command"], "echo hi");
    assert_eq!(payload["session_id"], "session-123");
    assert_eq!(payload["cwd"], "/some/cwd");
    let _ = std::fs::remove_file(&captured);
}

#[tokio::test]
async fn stop_hook_blocks_on_exit_2() {
    let settings = settings_with_hooks("Stop", "*", "echo 'not done yet' >&2; exit 2");
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop("sess", "/tmp", None).await;
    assert_eq!(decision, StopDecision::Block("not done yet".to_string()));
}

#[tokio::test]
async fn stop_hook_blocks_on_stdout_decision_block() {
    let settings = settings_with_hooks(
        "Stop",
        "*",
        r#"echo '{"decision":"block","reason":"keep going"}'"#,
    );
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop("sess", "/tmp", None).await;
    assert_eq!(decision, StopDecision::Block("keep going".to_string()));
}

#[tokio::test]
async fn stop_hook_allows_on_exit_0_without_decision() {
    let settings = settings_with_hooks("Stop", "*", "exit 0");
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop("sess", "/tmp", None).await;
    assert_eq!(decision, StopDecision::Allow);
}

#[tokio::test]
async fn stop_hook_allows_with_warning_on_other_nonzero_exit() {
    let settings = settings_with_hooks("Stop", "*", "echo 'boom' >&2; exit 1");
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop("sess", "/tmp", None).await;
    assert_eq!(decision, StopDecision::Allow);
}

#[tokio::test]
async fn unsupported_hook_type_is_non_blocking_for_pre_tool_use() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "PreToolUse".to_string(),
        vec![oh_my_moda_config::settings::HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![oh_my_moda_config::settings::HookCommand {
                kind: "python".to_string(),
                command: "whatever".to_string(),
            }],
        }],
    );
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({}), "sess", "/tmp", None)
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Allow);
}
