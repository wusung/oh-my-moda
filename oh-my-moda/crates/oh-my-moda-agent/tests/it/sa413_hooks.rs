//! SA-413：REQ-309 第二批 hook 事件整合測試（SubagentStart、StopFailure、PostToolBatch、
//! PermissionDenied、UserPromptExpansion）。直接驗證 Hooks 執行與結果合併。
#![cfg(unix)]

use oh_my_moda_config::settings::{HookCommand, HookMatcher, PermissionMode, Settings};
use oh_my_moda_hooks::{
    FinishedToolCall, HookPaths, Hooks, PermissionDeniedInput, PostToolBatchInput,
    StopFailureInput, SubagentStartInput, UserPromptExpansionInput,
};
use serde_json::{json, Value};

fn hook_command(output: &str) -> HookCommand {
    HookCommand {
        command: format!("echo '{}'", output),
        ..Default::default()
    }
}

fn settings_with_event(event: &str, output: &str) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = PermissionMode::Auto;
    let hooks = vec![hook_command(output)];
    settings
        .hooks
        .hooks
        .insert(event.to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    settings
}

#[tokio::test]
async fn subagent_start_fires_and_returns_context() {
    let settings = settings_with_event("SubagentStart", r#"{"additionalContext":"subagent ctx"}"#);
    let hooks = Hooks::new(settings);
    let input = SubagentStartInput {
        session_id: "sess",
        cwd: "/tmp",
        paths: HookPaths {
            scratchpad_dir: None,
            transcript_path: None,
            agent: None,
        },
        agent_id: "agent-1",
        agent_type: "general",
    };
    let outcome = hooks.run_subagent_start(input).await;
    assert_eq!(outcome.contexts, vec!["subagent ctx".to_string()]);
}

#[tokio::test]
async fn stop_failure_runs_without_collecting_output() {
    let settings = settings_with_event("StopFailure", "ignored");
    let hooks = Hooks::new(settings);
    let input = StopFailureInput {
        session_id: "sess",
        cwd: "/tmp",
        paths: HookPaths::default(),
        error: "server_error",
        last_assistant_message: "msg",
        effort: None,
        model: None,
        context_window: None,
    };
    let outcome = hooks.run_stop_failure(input).await;
    assert!(outcome.failures.is_empty());
}

#[tokio::test]
async fn post_tool_batch_returns_context() {
    let settings = settings_with_event(
        "PostToolBatch",
        r#"{"hookSpecificOutput":{"hookEventName":"PostToolBatch","additionalContext":"batch ctx"}}"#,
    );
    let hooks = Hooks::new(settings);
    let input = PostToolBatchInput {
        session_id: "sess",
        cwd: "/tmp",
        scratchpad_dir: None,
        transcript_path: None,
        permission_mode: "auto",
        agent: None,
        tool_calls: vec![FinishedToolCall {
            tool_name: "bash".to_string(),
            tool_input: json!({"command": "echo hi"}),
            tool_use_id: "call_1".to_string(),
            tool_response: json!("hi"),
        }],
    };
    let outcome = hooks.run_post_tool_batch(input).await;
    assert_eq!(outcome.contexts, vec!["batch ctx".to_string()]);
}

#[tokio::test]
async fn permission_denied_records_retry() {
    let settings = settings_with_event("PermissionDenied", r#"{"hookSpecificOutput":{"retry":true}}"#);
    let hooks = Hooks::new(settings);
    let input = PermissionDeniedInput {
        session_id: "sess",
        cwd: "/tmp",
        paths: HookPaths::default(),
        tool_name: "bash",
        tool_input: &json!({"command": "echo hi"}),
        tool_use_id: "call_1",
        reason: "denied by classifier",
        mcp_server: None,
    };
    let outcome = hooks.run_permission_denied(input).await;
    assert!(outcome.retry);
}

#[tokio::test]
async fn user_prompt_expansion_blocks_on_block() {
    let settings = settings_with_event("UserPromptExpansion", r#"{"decision":"block","reason":"RB"}"#);
    let hooks = Hooks::new(settings);
    let input = UserPromptExpansionInput {
        session_id: "sess",
        cwd: "/tmp",
        paths: HookPaths::default(),
        expansion_type: "slash_command",
        command_name: "test",
        command_args: "--arg",
        command_source: Some("user"),
        prompt: "hello",
    };
    let outcome = hooks.run_user_prompt_expansion(input).await;
    assert!(outcome.block.is_some());
    assert_eq!(outcome.block.as_deref(), Some("RB"));
}
