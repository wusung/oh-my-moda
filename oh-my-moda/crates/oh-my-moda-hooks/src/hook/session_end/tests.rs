use super::*;
use crate::{Hooks, PluginHooks};
use oh_my_moda_config::settings::{HookCommand, HookMatcher, HookTimeout, Settings};
use std::time::Duration;

const EVENT: &str = "SessionEnd";

fn hook(command: &str) -> HookCommand {
    serde_json::from_value(json!({"type": "command", "command": command})).unwrap()
}

fn input<'a>(reason: &'a str) -> SessionEndInput<'a> {
    SessionEndInput {
        session_id: "sess",
        cwd: "/tmp",
        scratchpad_dir: None,
        transcript_path: None,
        reason,
    }
}

async fn run(hooks: Vec<HookCommand>, reason: &str) -> Vec<String> {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: String::new(), hooks, ..Default::default() }],
    );
    Hooks::new(settings).run_session_end(input(reason)).await
}

fn failed(command: &str, detail: &str) -> String {
    format!("SessionEnd hook [{command}] failed: {detail}")
}

/// budget：無設定、自己的 timeout、超過 60 秒、環境變數。
#[test]
fn budget_no_setting() {
    assert_eq!(budget([].into_iter(), None), DEFAULT);
}

#[test]
fn budget_setting_max() {
    assert_eq!(budget(vec![Duration::from_secs(5)].into_iter(), None), Duration::from_secs(5));
}

#[test]
fn budget_cap_60s() {
    assert_eq!(budget(vec![Duration::from_secs(120)].into_iter(), None), MAX);
}

#[test]
fn budget_env() {
    let secs = Duration::from_secs;
    assert_eq!(budget([].into_iter(), Some(secs(10))), secs(10));
    assert_eq!(budget([secs(5)].into_iter(), Some(secs(2))), secs(2), "環境變數取代設定，即使比較小");
    assert_eq!(budget([].into_iter(), Some(secs(90))), secs(90), "環境變數不受 60 秒上限限制");
}

/// limit：自己的 timeout、環境變數、預設、不超過 budget。
#[test]
fn limit_own() {
    assert_eq!(limit(Some(Duration::from_secs(5)), None, Duration::from_secs(10)), Duration::from_secs(5));
}

#[test]
fn limit_env() {
    assert_eq!(limit(None, Some(Duration::from_secs(8)), Duration::from_secs(10)), Duration::from_secs(8));
}

#[test]
fn limit_default() {
    assert_eq!(limit(None, None, Duration::from_secs(10)), DEFAULT);
}

#[test]
fn limit_min_budget() {
    assert_eq!(limit(Some(Duration::from_secs(50)), None, Duration::from_secs(10)), Duration::from_secs(10));
}

/// matcher：clear 只在 reason 是 clear 時執行。
#[test]
fn matcher_matches_reason() {
    let mut settings = Settings::default();
    settings.hooks.hooks.insert(
        EVENT.to_string(),
        vec![HookMatcher { matcher: "clear".to_string(), hooks: vec![hook("true")], ..Default::default() }],
    );
    let hooks = Hooks::new(settings);
    assert_eq!(hooks.matching_hooks(EVENT, "clear").len(), 1);
    assert!(hooks.matching_hooks(EVENT, "resume").is_empty());
    assert!(hooks.matching_hooks(EVENT, "other").is_empty());
}

/// 輸入欄位逐字比對；沒有的路徑省略。
#[test]
fn payload_contains_provided_fields() {
    let input = SessionEndInput { session_id: "s", cwd: "/tmp", scratchpad_dir: None, transcript_path: None, reason: "other" };
    let got = payload(&input);
    assert_eq!(got, json!({"hook_event_name": "SessionEnd", "session_id": "s", "cwd": "/tmp", "reason": "other"}));

    let full = SessionEndInput {
        session_id: "s",
        cwd: "/tmp",
        scratchpad_dir: Some(std::path::Path::new("/scratch")),
        transcript_path: Some(std::path::Path::new("/transcript.jsonl")),
        reason: "clear",
    };
    let got = payload(&full);
    assert_eq!(got["scratchpad_dir"], "/scratch");
    assert_eq!(got["transcript_path"], "/transcript.jsonl");
    assert_eq!(got["reason"], "clear");
}

/// exit 0 加 systemMessage → 沒有訊息。
#[tokio::test]
async fn exit_zero_no_failure() {
    let got = run(vec![hook("printf '{\"systemMessage\":\"x\"}'")], "other").await;
    assert!(got.is_empty(), "{got:?}");
}

/// exit 1 有一則訊息。
#[tokio::test]
async fn exit_one_failure() {
    let got = run(vec![hook("exit 1")], "other").await;
    assert_eq!(got, [failed("exit 1", "hook failed with exit code 1: no stderr output")]);
}

/// exit 2 有一則訊息，code 是 Some(2)。
#[tokio::test]
async fn exit_two_failure() {
    let got = run(vec![hook("echo boom >&2; exit 2")], "other").await;
    assert_eq!(got, [failed("echo boom >&2; exit 2", "hook failed with exit code 2: boom")]);
}

/// 逾時有一則訊息。
#[tokio::test]
async fn timeout_failure() {
    let mut settings = Settings::default();
    let mut h = hook("sleep 1");
    h.timeout = HookTimeout::After(Duration::from_millis(200));
    settings.hooks.hooks.insert(EVENT.to_string(), vec![HookMatcher { matcher: String::new(), hooks: vec![h], ..Default::default() }]);
    let got = Hooks::new(settings).run_session_end(input("other")).await;
    assert_eq!(got, [failed("sleep 1", "hook failed: hook timed out after 0.2s")]);
}

/// 外掛的 hook 會執行，但它的 `timeout` 不提高預算。
#[tokio::test]
async fn plugin_hooks_run_within_the_default_budget() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    let ran = dir.path().join("ran");
    for (seconds, failures) in [(0, 0), (4, 1)] {
        let command = format!("touch '{}'; sleep {seconds}", ran.display());
        let group = json!({"hooks": [{"type": "command", "command": command, "timeout": 30}]});
        let plugin = PluginHooks {
            name: "p".into(),
            root: dir.path().to_path_buf(),
            data_dir: Some(dir.path().join("data")),
            groups: vec![(EVENT.to_string(), serde_json::from_value(group).unwrap())],
            keep_alive: std::sync::Arc::new(()),
        };
        let got = Hooks::new(Settings::default()).with_plugins(vec![plugin]).run_session_end(input("other")).await;
        assert!(ran.exists(), "外掛的 hook 沒有執行");
        std::fs::remove_file(&ran).unwrap();
        assert_eq!(got.len(), failures, "{got:?}");
        assert!(got.iter().all(|f| f.ends_with("timed out after 1.5s")), "{got:?}");
    }
}
