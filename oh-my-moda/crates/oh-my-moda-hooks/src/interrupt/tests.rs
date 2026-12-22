use crate::Hooks;
use super::{InterruptDecision, InterruptSource};
use oh_my_moda_config::settings::Settings;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path(tag: &str) -> std::path::PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "ommd-interrupt-test-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ))
}

fn settings_with_interrupt(command: &str) -> Settings {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        "Interrupt".to_string(),
        vec![oh_my_moda_config::settings::HookMatcher {
            matcher: "*".to_string(),
            hooks: vec![oh_my_moda_config::settings::HookCommand {
                kind: "command".to_string(),
                command: command.to_string(),
                ..Default::default()
            }],
        }],
    );
    settings
}

#[tokio::test]
async fn run_interrupt_no_registered_hooks_allows() {
    let settings = Settings::default();
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt("sess-1", "/tmp", InterruptSource::System { reason: "timeout".into() }, None)
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
}

#[tokio::test]
async fn run_interrupt_runs_hook_and_payload_source_person() {
    let captured = temp_path("person-payload");
    let captured_s = captured.to_str().unwrap().to_string();
    let script = format!("cat > {captured_s}; exit 0");
    let settings = settings_with_interrupt(&script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt(
            "sess-1",
            "/some/cwd",
            InterruptSource::Person { channel: Some("keyboard".into()) },
            None,
        )
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
    let payload: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
    assert_eq!(payload["hook_event_name"], "Interrupt");
    assert_eq!(payload["session_id"], "sess-1");
    assert_eq!(payload["cwd"], "/some/cwd");
    assert_eq!(payload["source"]["type"], "person");
    assert_eq!(payload["source"]["channel"], "keyboard");
    let _ = std::fs::remove_file(&captured);
}

#[tokio::test]
async fn run_interrupt_source_session_unknown_when_unavailable() {
    let captured = temp_path("session-payload");
    let captured_s = captured.to_str().unwrap().to_string();
    let script = format!("cat > {captured_s}; exit 0");
    let settings = settings_with_interrupt(&script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt(
            "sess-2",
            "/some/cwd",
            InterruptSource::Session { source_session: "unknown".into() },
            None,
        )
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
    let payload: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
    assert_eq!(payload["source"]["type"], "session");
    assert_eq!(payload["source"]["source_session"], "unknown");
    let _ = std::fs::remove_file(&captured);
}

#[tokio::test]
async fn run_interrupt_source_system_reason() {
    let captured = temp_path("system-payload");
    let captured_s = captured.to_str().unwrap().to_string();
    let script = format!("cat > {captured_s}; exit 0");
    let settings = settings_with_interrupt(&script);
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt(
            "sess-3",
            "/some/cwd",
            InterruptSource::System { reason: "resource-limit".into() },
            None,
        )
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
    let payload: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
    assert_eq!(payload["source"]["type"], "system");
    assert_eq!(payload["source"]["reason"], "resource-limit");
    let _ = std::fs::remove_file(&captured);
}

#[tokio::test]
async fn run_interrupt_hook_exit2_does_not_block() {
    let settings = settings_with_interrupt("echo 'interrupt-hook-fail' >&2; exit 2");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt("sess-4", "/tmp", InterruptSource::Person { channel: None }, None)
        .await;
    // FR-109-07：hook 失敗不得阻斷或恢復中斷，一律 Allow。
    assert_eq!(decision, InterruptDecision::Allow);
}

#[tokio::test]
async fn run_interrupt_hook_nonzero_exit_does_not_block() {
    let settings = settings_with_interrupt("echo boom >&2; exit 1");
    let hooks = Hooks::new(settings);
    let decision = hooks
        .run_interrupt("sess-5", "/tmp", InterruptSource::System { reason: "unknown".into() }, None)
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
}

#[tokio::test]
async fn run_interrupt_scratchpad_dir_forwarded() {
    let captured = temp_path("scratchpad-payload");
    let captured_s = captured.to_str().unwrap().to_string();
    let script = format!("cat > {captured_s}; exit 0");
    let settings = settings_with_interrupt(&script);
    let hooks = Hooks::new(settings);
    let dir = std::path::Path::new("/tmp/scratchpad");
    let decision = hooks
        .run_interrupt("sess-6", "/tmp", InterruptSource::Person { channel: None }, Some(dir))
        .await;
    assert_eq!(decision, InterruptDecision::Allow);
    let payload: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&captured).unwrap()).unwrap();
    assert_eq!(payload["scratchpad_dir"], "/tmp/scratchpad");
    let _ = std::fs::remove_file(&captured);
}
