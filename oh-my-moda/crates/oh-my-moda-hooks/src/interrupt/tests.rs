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
    assert_eq!(payload["source"], "user");
    assert_eq!(payload["reason"], "stop");
    assert_eq!(payload["via"], "terminal");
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
    assert_eq!(payload["source"], "user");
    assert!(payload.get("ommd_source_session").is_none(), "{payload}");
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
    assert_eq!(payload["source"], "system");
    assert_eq!(payload["reason"], "other");
    assert!(payload.get("ommd_reason").is_none(), "{payload}");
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

/// FR-109-04～06：各來源的欄位；不適用的欄位不輸出。
#[test]
fn payload_fields_of_each_source() {
    let session = |id: &str| InterruptSource::Session { source_session: id.into() }.to_json_value();
    let person = InterruptSource::Person { channel: Some("signal".into()) };
    assert_eq!(person.to_json_value(), serde_json::json!({"source": "user", "reason": "stop", "via": "terminal"}));
    assert_eq!(session("abc"), serde_json::json!({"source": "session", "reason": "stop", "ommd_source_session": "abc"}));
    let denied = InterruptSource::PermissionDenied { channel: None };
    let expected = serde_json::json!({"source": "user", "reason": "permission_denied", "via": "terminal"});
    assert_eq!(denied.to_json_value(), expected);
    for unknown in ["", "unknown"] {
        assert_eq!(session(unknown), serde_json::json!({"source": "user", "reason": "stop"}));
    }
    let timeout = InterruptSource::System { reason: "timeout".into() };
    let expected = serde_json::json!({"source": "system", "reason": "other", "ommd_reason": "timeout"});
    assert_eq!(timeout.to_json_value(), expected);
    let other = InterruptSource::System { reason: "shutdown".into() };
    assert_eq!(other.to_json_value(), serde_json::json!({"source": "system", "reason": "other"}));
}

/// AC-109-07：清單為完整比對，其他寫法為正規表示式；無效的正規表示式不執行。
#[test]
fn matcher_is_compared_with_the_source() {
    for matcher in ["user", "user|system", "user, system", "^us", "*", ""] {
        assert!(super::source_matches(matcher, "user"), "{matcher}");
    }
    for matcher in ["us", "User", "session", "person", "["] {
        assert!(!super::source_matches(matcher, "user"), "{matcher}");
    }
}

/// 只執行 `matcher` 符合的 hook。
#[tokio::test]
async fn run_interrupt_applies_the_matcher() {
    for (matcher, runs) in [("user", true), ("session|system", false)] {
        let captured = temp_path("matcher");
        let mut settings = settings_with_interrupt(&format!("cat > {}", captured.display()));
        settings.hooks.hooks.get_mut("Interrupt").unwrap()[0].matcher = matcher.to_string();
        Hooks::new(settings).run_interrupt("sess-7", "/tmp", InterruptSource::Person { channel: None }, None).await;
        assert_eq!(captured.exists(), runs, "{matcher}");
        let _ = std::fs::remove_file(&captured);
    }
}
