use super::*;
use oh_my_moda_config::settings::HookCommand;
use serde_json::{json, Value};

fn hook_matcher(matcher: &str, command: &str) -> HookMatcher {
    HookMatcher {
        matcher: matcher.to_string(),
        hooks: vec![HookCommand {
            kind: "command".to_string(),
            command: command.to_string(),
            ..Default::default()
        }],
    }
}
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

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
                ..Default::default()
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

#[tokio::test]
async fn pre_tool_use_allows_when_hook_exits_zero_silently() {
    let settings = settings_with_hooks("PreToolUse", "Bash", "exit 0");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp", HookPaths::default())
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Unset);
}

#[tokio::test]
async fn pre_tool_use_denies_on_exit_2_with_stderr_reason() {
    let settings = settings_with_hooks("PreToolUse", "Bash", "echo '已攔截' >&2; exit 2");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({"command": "git stash"}), "sess", "/tmp", HookPaths::default())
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
        let outcome = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default()).await;
        assert_eq!(outcome.decision, PreToolUseDecision::Unset, "{command}");
        assert_eq!(outcome.failures.len(), 1, "{command}");
        let notice = &outcome.failures[0];
        assert!(notice.starts_with("PreToolUse:Bash hook failed\n"), "{notice}");
        assert!(notice.contains(detail), "{notice}");
    }
}

/// Paused clock: advance virtual time past the default 600s hook timeout while the hook
/// hangs; the hook failure must be non-blocking and reported.
#[tokio::test(start_paused = true)]
async fn pre_tool_use_timeout_is_non_blocking() {
    let hooks = Hooks::new(settings_with_hooks("PreToolUse", "Bash", "exec sleep 150"));
    let handle = tokio::spawn(async move {
        hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default()).await
    });
    for _ in 0..61 {
        tokio::time::advance(Duration::from_secs(10)).await;
        if handle.is_finished() {
            break;
        }
    }
    let outcome = handle.await.unwrap();
    assert_eq!(outcome.decision, PreToolUseDecision::Unset);
    assert_eq!(outcome.failures.len(), 1);
    assert!(
        outcome.failures[0].contains("timed out after 600s"),
        "{:?}",
        outcome.failures
    );
}

#[tokio::test]
async fn pre_tool_use_exit_2_after_failed_hook_still_denies() {
    let mut settings = settings_with_hooks("PreToolUse", "Bash", "exit 1");
    let groups = settings.hooks.hooks.get_mut("PreToolUse").unwrap();
    groups[0].hooks.push(oh_my_moda_config::settings::HookCommand {
        kind: "command".to_string(),
        command: "echo guard >&2; exit 2".to_string(),
        ..Default::default()
    });
    let hooks = Hooks::new(settings);
    let outcome = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default()).await;
    assert_eq!(outcome.decision, PreToolUseDecision::Deny("guard".to_string()));
    assert_eq!(outcome.failures.len(), 1);
}

#[tokio::test]
async fn pre_tool_use_denies_on_stdout_deny_json() {
    let script = r#"echo '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"nope"}}'; exit 0"#;
    let settings = settings_with_hooks("PreToolUse", "Bash", script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default())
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
        .run_pre_tool_use("bash", &json!({"command": "echo hi"}), "sess", "/tmp", HookPaths::default())
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Unset);
    assert!(!marker.exists(), "hook must not run for non-matching tool");

    // ... and must run for a matching tool.
    let decision = hooks
        .run_pre_tool_use("edit", &json!({}), "sess", "/tmp", HookPaths::default())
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
            HookPaths::default(),
        )
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Unset);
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
    let decision = hooks.run_stop(StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await;
    assert_eq!(decision, StopOutcome { reasons: vec!["not done yet".to_string()], ..Default::default() });
}

#[tokio::test]
async fn stop_hook_blocks_on_stdout_decision_block() {
    let settings = settings_with_hooks(
        "Stop",
        "*",
        r#"echo '{"decision":"block","reason":"keep going"}'"#,
    );
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop(StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await;
    assert_eq!(decision, StopOutcome { reasons: vec!["keep going".to_string()], ..Default::default() });
}

#[tokio::test]
async fn stop_hook_allows_on_exit_0_without_decision() {
    let settings = settings_with_hooks("Stop", "*", "exit 0");
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop(StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await;
    assert_eq!(decision, StopOutcome::default());
}

#[tokio::test]
async fn stop_hook_allows_with_warning_on_other_nonzero_exit() {
    let settings = settings_with_hooks("Stop", "*", "echo 'boom' >&2; exit 1");
    let hooks = Hooks::new(settings);
    let decision = hooks.run_stop(StopInput { session_id: "sess", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await;
    assert_eq!(decision, StopOutcome::default());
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
                ..Default::default()
            }],
        }],
    );
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default())
        .await
        .decision;
    assert_eq!(decision, PreToolUseDecision::Unset);
}

/// REQ-129 heartbeat debug sink for the single test that asserts observable
/// heartbeats. All other heartbeat assertions use the `heartbeat_enabled`
/// field to avoid racing on the process-wide `debug::init` OnceLock.
const HB_DEBUG_TAG: &str = "heartbeat-debug";

fn hb_debug_path() -> std::path::PathBuf {
    temp_path(HB_DEBUG_TAG)
}

/// REQ-129 heartbeat tests. `std::env::set_var` is forbidden in this crate, so
/// `OMMD_NONINTERACTIVE` cannot be flipped; `Hooks::new`'s env read is covered
/// by the default-false path below, and `run_hook_command` is driven directly
/// with an explicit `heartbeat_enabled`. Only this module's `heartbeat_send`
/// test initializes `debug::init`, avoiding races on the process-wide `OnceLock`.

fn hb_hook(command: &str) -> HookCommand {
    HookCommand {
        kind: "command".to_string(),
        command: command.to_string(),
        ..Default::default()
    }
}

/// `send_heartbeat` writes exactly one progress line carrying only the hook
/// identifier — never hook stdout/stderr or any secret (AC-129-04).
#[test]
fn heartbeat_send_writes_progress_only() {
    let dbg_path = hb_debug_path();
    let _ = std::fs::remove_file(&dbg_path);
    let _ = oh_my_moda_config::debug::init(Some("hooks"), Some(dbg_path.as_path()));

    send_heartbeat("sh -c 'exec sleep 150'");
    send_heartbeat("sh -c 'exec sleep 150'");

    let content = std::fs::read_to_string(&dbg_path).unwrap_or_default();
    let lines: Vec<&str> = content
        .lines()
        .filter(|l| l.contains("hook progress: still running"))
        .collect();
    assert_eq!(lines.len(), 2, "expected exactly 2 heartbeat lines: {content:?}");
    assert!(
        lines.iter().all(|l| l.contains("hook progress: still running")),
        "unexpected heartbeat format: {lines:?}"
    );
}

/// `run_hook_command` with heartbeat enabled still runs a short command to
/// completion (NFR-129-03: no perceptible overhead for short hooks).
#[tokio::test]
async fn heartbeat_enabled_runs_short_command() {
    let hook = hb_hook("exit 0");
    let context = json!({});
    match run_hook_command("PreToolUse", &hook, &context, true, None).await {
        HookOutcome::Success { stdout } => assert!(stdout.is_empty()),
        other => panic!("short command should succeed, got {other:?}"),
    }
}

/// `run_hook_command` with heartbeat disabled behaves as before (AC-129-02).
#[tokio::test]
async fn heartbeat_disabled_runs_short_command() {
    let hook = hb_hook("exit 0");
    let context = json!({});
    match run_hook_command("PreToolUse", &hook, &context, false, None).await {
        HookOutcome::Success { stdout } => assert!(stdout.is_empty()),
        other => panic!("short command should succeed, got {other:?}"),
    }
}

/// Default (no OMMD_NONINTERACTIVE): heartbeat disabled (AC-129-03 / FR-129-05).
#[test]
fn heartbeat_disabled_by_default() {
    let hooks = Hooks::new(settings_with_hooks("PreToolUse", "Bash", "exec sleep 75"));
    assert!(
        !hooks.heartbeat_enabled,
        "default/interactive must disable heartbeat"
    );
}

/// 欄位完全相同的 hook 只留第一個，與類型、matcher 無關（FR-305-12、D-177）；任一欄位不同就都執行。
#[test]
fn identical_hooks_are_collected_once() {
    let groups = json!({"PreToolUse": [
        {"matcher": "Bash", "hooks": [{"command": "x"}, {"type": "http", "url": "http://127.0.0.1/"}, {"command": "x"}]},
        {"matcher": "Bash|Read", "hooks": [
            {"type": "http", "url": "http://127.0.0.1/"}, {"command": "x"}, {"command": "x", "onFailure": "block"}
        ]}
    ]});
    let settings = Settings { hooks: serde_json::from_value(groups).unwrap(), ..Default::default() };
    let found = Hooks::new(settings).matching_hooks("PreToolUse", "Bash");
    let kinds: Vec<_> = found.iter().map(|h| (h.hook.kind.as_str(), h.hook.on_failure)).collect();
    use oh_my_moda_config::settings::HookOnFailure::{Block, Continue};
    assert_eq!(kinds, [("command", Continue), ("http", Continue), ("command", Block)]);
}

/// SA-392：`matching_hooks` 順序為設定檔 → 代理 → 外掛；代理與另外兩個來源不去重，
/// `Matched.plugin` 對設定檔／代理為 `None`。
#[test]
fn matching_hooks_order_settings_agent_plugin() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert("PreToolUse".to_string(), vec![hook_matcher("Bash", "echo settings")]);
    let mut hooks = Hooks::new(settings);
    hooks.set_agent(vec![("PreToolUse".to_string(), hook_matcher("*", "echo agent"))]);
    hooks.set_plugins(vec![PluginHooks {
        name: "p".to_string(),
        root: std::path::PathBuf::from("/tmp"),
        data_dir: None,
        groups: vec![("PreToolUse".to_string(), hook_matcher("*", "echo plugin"))],
        keep_alive: std::sync::Arc::new(()),
    }]);
    let matched = hooks.matching_hooks("PreToolUse", "Bash");
    let sources: Vec<bool> = matched.iter().map(|m| m.plugin.is_some()).collect();
    assert_eq!(sources, [false, false, true]);
}

/// SA-392：`HookPaths::agent` 寫入 `PreToolUse` 輸入。
#[tokio::test]
async fn pre_tool_use_as_carries_agent_id_and_type() {
    let out = temp_path("pretool-agent");
    let command = format!("sh -c 'cat > {}'", out.display());
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "PreToolUse".to_string(),
        vec![HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![HookCommand { kind: "command".to_string(), command, ..Default::default() }],
        }],
    );
    let hooks = Hooks::new(settings);
    let _ = hooks
        .run_pre_tool_use("bash", &json!({"command": "echo x"}), "sess", "/tmp", HookPaths { agent: Some(("agent-1", "explorer")), ..Default::default() })
        .await;
    let content = std::fs::read_to_string(&out).unwrap();
    let input: Value = serde_json::from_str(&content).unwrap();
    assert_eq!(input["agent_id"], "agent-1");
    assert_eq!(input["agent_type"], "explorer");
    assert_eq!(input["hook_event_name"], "PreToolUse");
}

/// SA-392：沒有代理時不寫入 `agent_id`／`agent_type`。
#[tokio::test]
async fn pre_tool_use_without_agent_has_no_agent_fields() {
    let out = temp_path("pretool-noagent");
    let command = format!("sh -c 'cat > {}'", out.display());
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "PreToolUse".to_string(),
        vec![HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![HookCommand { kind: "command".to_string(), command, ..Default::default() }],
        }],
    );
    let hooks = Hooks::new(settings);
    let _ = hooks.run_pre_tool_use("bash", &json!({}), "sess", "/tmp", HookPaths::default()).await;
    let content = std::fs::read_to_string(&out).unwrap();
    let input: Value = serde_json::from_str(&content).unwrap();
    let obj = input.as_object().unwrap();
    assert!(!obj.contains_key("agent_id"));
    assert!(!obj.contains_key("agent_type"));
}

/// SA-392：只有代理設定 hook 時，各事件的預先檢查也要成立。
#[test]
fn agent_hooks_pass_the_checks_that_skip_unused_events() {
    let checks = |event: &str| {
        let mut hooks = Hooks::new(Settings::default());
        hooks.set_agent(vec![(event.to_string(), hook_matcher("*", "echo agent"))]);
        (hooks.has_post_tool("bash"), hooks.has_permission_request("bash"), hooks.has_user_prompt())
    };
    assert_eq!(checks("PostToolUse"), (true, false, false));
    assert_eq!(checks("PostToolUseFailure"), (true, false, false));
    assert_eq!(checks("PermissionRequest"), (false, true, false));
    assert_eq!(checks("UserPromptSubmit"), (false, false, true));
    assert_eq!(checks("PreToolUse"), (false, false, false));
}

/// SA-394：代理定義的 `Stop` 在子代理結束時以 `SubagentStop` 執行；`Stop` 的 matcher 不看。
#[test]
fn agent_stop_hooks_run_as_subagent_stop() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert("Stop".to_string(), vec![hook_matcher("Read", "echo agent-stop")]);
    let mut hooks = Hooks::new(settings);
    let matched = hooks.matching_hooks("SubagentStop", "zt");
    assert_eq!(matched.len(), 1, "SubagentStop 應匹配代理的 Stop：1 個");
    assert_eq!(matched[0].hook.command, "echo agent-stop");
    let stopped = hooks.matching_hooks("Stop", "");
    assert_eq!(stopped.len(), 1, "主會話事件 Stop 應匹配代理的 Stop：1 個");
    // 同樣的 `Stop` 改放設定檔：主會話事件 `Stop` 會匹配（1 個），但 `SubagentStop` 不會（0 個）。
    let mut settings2 = Settings::default();
    settings2.hooks.hooks.insert("Stop".to_string(), vec![hook_matcher("Read", "echo settings-stop")]);
    let hooks2 = Hooks::new(settings2);
    let stopped2 = hooks2.matching_hooks("Stop", "");
    assert_eq!(stopped2.len(), 1, "設定檔 Stop 事件應有 1 個");
    let subagent2 = hooks2.matching_hooks("SubagentStop", "zt");
    assert_eq!(subagent2.len(), 0, "設定檔 SubagentStop 事件不應有代理的 Stop");
}
