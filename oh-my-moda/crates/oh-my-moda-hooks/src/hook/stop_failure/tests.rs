use super::StopFailureOutcome;
use crate::{HookPaths, Hooks, StopFailureInput};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};

async fn run_with(commands: &[&str]) -> StopFailureOutcome {
    let mut settings = Settings::default();
    let hooks: Vec<HookCommand> = commands
        .iter()
        .map(|c| HookCommand { command: c.to_string(), ..Default::default() })
        .collect();
    settings
        .hooks
        .hooks
        .insert("StopFailure".to_string(), vec![HookMatcher { hooks, ..Default::default() }]);
    Hooks::new(settings)
        .run_stop_failure(StopFailureInput {
            session_id: "sess",
            cwd: "/tmp",
            paths: HookPaths::default(),
            error: "server_error",
            last_assistant_message: "msg",
            effort: None,
            model: None,
            context_window: None,
        })
        .await
}

#[tokio::test]
async fn no_hooks_returns_default() {
    let outcome = run_with(&[]).await;
    assert_eq!(outcome, StopFailureOutcome::default());
}

#[tokio::test]
async fn all_exit_codes_are_ignored() {
    for cmd in ["exit 0", "exit 1", "exit 2", "echo ok"] {
        let outcome = run_with(&[cmd]).await;
        assert!(outcome.failures.is_empty(), "{cmd} should produce no failures");
    }
}

#[tokio::test]
async fn exit_2_and_success_are_ignored() {
    let outcome = run_with(&["exit 2"]).await;
    assert!(outcome.failures.is_empty());
    let outcome = run_with(&["echo ok"]).await;
    assert!(outcome.failures.is_empty());
}
