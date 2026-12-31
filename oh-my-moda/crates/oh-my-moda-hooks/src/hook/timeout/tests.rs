//! D-112（REQ-004 AC-004-05）：hook 逾時。設定一律由 JSON 載入，連同解析一起驗證。
use crate::{
    Hooks, HookPaths, InterruptDecision, InterruptSource, PreToolUseDecision, StopInput, StopOutcome,
};
use oh_my_moda_config::settings::{HookCommand, Settings};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

fn hooks_from(event: &str, hook: Value) -> Hooks {
    let mut settings = Settings::default();
    settings.hooks = serde_json::from_value(json!({ event: [{"hooks": [hook]}] })).unwrap();
    Hooks::new(settings)
}

/// hook 的子程序（非 `sh` 本身）把 pid 寫入 `pid_file` 後 `sleep 5`。
fn sleeping_command(pid_file: &Path) -> String {
    format!("sh -c 'echo $$ > {}; exec sleep 5'; echo late", pid_file.display())
}

fn is_running(pid: &str) -> bool {
    let out = std::process::Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_string();
    !stat.is_empty() && !stat.starts_with('Z')
}

/// 子程序須在 1 秒內消失（遠早於 `sleep 5` 自然結束）。
fn assert_child_gone(pid_file: &Path) {
    let pid = std::fs::read_to_string(pid_file).expect("hook child started").trim().to_string();
    let start = Instant::now();
    while is_running(&pid) {
        assert!(start.elapsed() < Duration::from_secs(1), "hook child {pid} still running");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn assert_about_one_second(start: Instant) {
    let elapsed = start.elapsed();
    assert!(
        elapsed >= Duration::from_millis(900) && elapsed < Duration::from_secs(3),
        "expected about 1s, took {elapsed:?}"
    );
}

fn default_secs(event: &str) -> u64 {
    super::effective_timeout(event, &HookCommand::default()).as_secs()
}

/// AC-004-05 (a)
#[test]
fn defaults_match_claude_code() {
    assert_eq!(default_secs("PreToolUse"), 600);
    assert_eq!(default_secs("Stop"), 600);
    assert_eq!(default_secs("Interrupt"), 30);
    assert_eq!(default_secs("UserPromptSubmit"), 30);
}

#[test]
fn field_overrides_default_and_invalid_falls_back() {
    let limit = |event: &str, timeout: Value| {
        let hook: HookCommand = serde_json::from_value(json!({"command": "x", "timeout": timeout})).unwrap();
        super::effective_timeout(event, &hook)
    };
    assert_eq!(limit("Interrupt", json!(90)), Duration::from_secs(90));
    assert_eq!(limit("Stop", json!(0.25)), Duration::from_millis(250));
    for bad in [json!(0), json!(-1), json!("5")] {
        assert_eq!(limit("Interrupt", bad.clone()), Duration::from_secs(30), "{bad}");
        assert_eq!(limit("PreToolUse", bad.clone()), Duration::from_secs(600), "{bad}");
    }
}

/// turn 中斷時 hook future 被丟棄：子程序樹一併終止。
#[tokio::test]
async fn dropped_hook_future_kills_hook_tree() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let hooks = hooks_from("Stop", json!({"command": sleeping_command(&pid_file)}));
    let run = hooks.run_stop(StopInput { session_id: "s", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() });
    assert!(tokio::time::timeout(Duration::from_millis(500), run).await.is_err());
    assert_child_gone(&pid_file);
}

/// AC-004-05 (b)
#[tokio::test]
async fn pre_tool_use_timeout_field_kills_hook_tree_without_blocking() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let hook = json!({"type": "command", "command": sleeping_command(&pid_file), "timeout": 1});
    let hooks = hooks_from("PreToolUse", hook);
    let start = Instant::now();
    let outcome = hooks.run_pre_tool_use("bash", &json!({}), "s", "/tmp", HookPaths::default()).await;
    assert_about_one_second(start);
    assert_eq!(outcome.decision, PreToolUseDecision::Unset);
    assert_eq!(outcome.failures.len(), 1);
    assert!(outcome.failures[0].ends_with("hook timed out after 1s"), "{:?}", outcome.failures);
    assert_child_gone(&pid_file);
}

/// AC-004-05 (c)
#[tokio::test]
async fn interrupt_timeout_field_kills_hook_tree() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let hook = json!({"type": "command", "command": sleeping_command(&pid_file), "timeout": 1});
    let hooks = hooks_from("Interrupt", hook);
    let start = Instant::now();
    let source = InterruptSource::Person { channel: None };
    let decision = hooks.run_interrupt("s", "/tmp", source, None).await;
    assert_about_one_second(start);
    assert_eq!(decision, InterruptDecision::Allow);
    assert_child_gone(&pid_file);
}

/// 逾時前已輸出的 block 決策要捨棄。
#[tokio::test]
async fn stop_timeout_discards_output_and_allows() {
    let command = r#"echo '{"decision":"block","reason":"no"}'; sleep 5"#;
    let hooks = hooks_from("Stop", json!({"command": command, "timeout": 0.5}));
    let start = Instant::now();
    assert_eq!(hooks.run_stop(StopInput { session_id: "s", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await, StopOutcome::default());
    assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
}
