//! D-209：`args` 寫法的執行。設定一律由 JSON 載入，連同解析一起驗證。
use super::substitute;
use crate::{
    Hooks, HookPaths, InterruptDecision, InterruptSource, PreToolUseDecision, PreToolUseOutcome,
    StopInput, StopOutcome,
};
use oh_my_moda_config::settings::{HookCommand, Settings};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(20);

fn hooks_from(event: &str, hook: Value) -> Hooks {
    let mut settings = Settings::default();
    settings.hooks = serde_json::from_value(json!({ event: [{"hooks": [hook]}] })).unwrap();
    Hooks::new(settings)
}

async fn pre_tool(hook: Value, input: Value) -> PreToolUseOutcome {
    let hooks = hooks_from("PreToolUse", hook);
    let run = hooks.run_pre_tool_use("bash", &input, "s", "/tmp", HookPaths::default());
    tokio::time::timeout(LIMIT, run).await.expect("hook 卡住")
}

fn denial(outcome: PreToolUseOutcome) -> String {
    match outcome.decision {
        PreToolUseDecision::Deny(reason) => reason,
        other => panic!("應擋下，實得 {other:?}：{:?}", outcome.failures),
    }
}

/// `sh -c <script> sh <args…>`，以 `args` 寫法直接執行。
fn direct(script: &str, args: &[&str]) -> Value {
    let mut list = vec!["-c", script, "sh"];
    list.extend(args);
    json!({"command": "sh", "args": list})
}

#[test]
fn only_the_braced_project_dir_is_substituted_once() {
    let vars = [("${CLAUDE_PROJECT_DIR}", OsString::from("/p ${CLAUDE_PROJECT_DIR}"))];
    let sub = |text: &str| substitute(text, &vars);
    assert_eq!(sub("a=${CLAUDE_PROJECT_DIR}/b"), "a=/p ${CLAUDE_PROJECT_DIR}/b");
    for text in ["", "$CLAUDE_PROJECT_DIR", "${HOME}", "$(id)", "${CLAUDE_PLUGIN_ROOT}"] {
        assert_eq!(sub(text), text);
    }
}

/// 子行程的工作目錄取自事件的 `cwd`（執行單元目錄），不取行程目錄。
#[tokio::test]
async fn hook_runs_in_the_event_cwd() {
    let dir = tempfile::tempdir().unwrap();
    let want = std::fs::canonicalize(dir.path()).unwrap();
    let hooks = hooks_from("PreToolUse", direct(r#"printf '%s' "$(pwd -P)" >&2; exit 2"#, &[]));
    let input = json!({});
    let run = hooks.run_pre_tool_use("bash", &input, "s", want.to_str().unwrap(), HookPaths::default());
    let outcome = tokio::time::timeout(LIMIT, run).await.expect("hook 卡住");
    assert_eq!(denial(outcome), want.display().to_string());
}

#[tokio::test]
async fn args_are_passed_verbatim() {
    let hook = direct(r#"printf '%s' "$#" >&2; printf '[%s]' "$@" >&2; exit 2"#, &["x y", "$HOME", ";", ""]);
    assert_eq!(denial(pre_tool(hook, json!({})).await), "4[x y][$HOME][;][]");
}

/// 執行檔不存在、沒有執行權限、`command` 空白、`args` 型別錯誤：都是 hook 失敗，且不印參數。
#[tokio::test]
async fn unstartable_hooks_fail_and_honor_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain");
    std::fs::write(&plain, "#!/bin/sh\nexit 0\n").unwrap();
    let cases = [
        (json!({"command": "/nonexistent/d209", "args": ["SECRET"]}), "No such file"),
        (json!({"command": plain, "args": ["SECRET"]}), "ermission denied"),
        (json!({"command": "true --flag", "args": []}), "No such file"),
        (json!({"command": " ", "args": ["SECRET"]}), "no \"command\""),
        (json!({"command": "true", "args": "SECRET"}), "got string"),
        (json!({"command": "true", "args": ["SECRET", 1]}), "number at index 1"),
        (json!({"command": "", "args": null}), "got null"),
    ];
    for (mut hook, detail) in cases {
        let outcome = pre_tool(hook.clone(), json!({})).await;
        assert_eq!(outcome.decision, PreToolUseDecision::Unset, "{hook}");
        assert_eq!(outcome.failures.len(), 1, "{hook}");
        assert!(outcome.failures[0].contains(detail), "{:?}", outcome.failures);
        hook["onFailure"] = json!("block");
        let reason = denial(pre_tool(hook, json!({})).await);
        assert!(reason.contains("blocking because onFailure is \"block\"") && reason.contains(detail), "{reason}");
        assert!(!reason.contains("SECRET") && !outcome.failures[0].contains("SECRET"), "{reason}");
    }
}

/// L4：不讀 stdin 的 hook 不卡住，讀 stdin 的 hook 收到完整內容。
#[tokio::test]
async fn large_stdin_does_not_block() {
    let input = json!({"command": "x".repeat(4 << 20)});
    let outcome = pre_tool(json!({"command": "true", "args": []}), input.clone()).await;
    assert!(outcome.failures.is_empty(), "{:?}", outcome.failures);
    let reason = denial(pre_tool(direct("wc -c >&2; exit 2", &[]), input).await);
    assert!(reason.trim().parse::<usize>().unwrap() > 4 << 20, "{reason}");
}

/// L4：逾時終止直接執行的程式與它的子程序。
#[tokio::test]
async fn timeout_kills_the_process_tree() {
    let dir = tempfile::tempdir().unwrap();
    let late = dir.path().join("late");
    let mut hook = direct(r#"sh -c 'sleep 2; touch "$1"' sh "$1"; exit 0"#, &[late.to_str().unwrap()]);
    hook["timeout"] = json!(0.3);
    hook["onFailure"] = json!("block");
    let start = Instant::now();
    let reason = denial(pre_tool(hook, json!({})).await);
    assert!(reason.contains("timed out") && start.elapsed() < Duration::from_secs(2), "{reason}");
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert!(!late.exists(), "逾時後子程序仍在執行");
}

#[tokio::test]
async fn stop_and_interrupt_use_args() {
    let stop = hooks_from("Stop", direct(r#"echo "$1" >&2; exit 2"#, &["keep going"]));
    assert_eq!(stop.run_stop(StopInput { session_id: "s", cwd: "/tmp", paths: HookPaths::default(), ..Default::default() }).await, StopOutcome { reasons: vec!["keep going".to_string()], ..Default::default() });

    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("a b");
    let hooks = hooks_from("Interrupt", json!({"command": "touch", "args": [mark]}));
    let source = InterruptSource::Person { channel: None };
    assert_eq!(hooks.run_interrupt("s", "/tmp", source, None).await, InterruptDecision::Allow);
    assert!(mark.exists());
}

fn plugin_with(root: &str, data: &str) -> crate::PluginHooks {
    crate::PluginHooks {
        name: "p".into(),
        root: root.into(),
        data_dir: Some(data.into()),
        groups: vec![],
        keep_alive: std::sync::Arc::new(()),
    }
}

fn env_of(cmd: &tokio::process::Command, key: &str) -> Option<String> {
    cmd.as_std()
        .get_envs()
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()))
}

#[test]
fn plugin_args_substitute_three_variables_once_and_set_env() {
    let plugin = plugin_with("/r", "/d");
    let hook: HookCommand = serde_json::from_value(json!({
        "command": "${CLAUDE_PLUGIN_ROOT}/run",
        "args": ["${CLAUDE_PLUGIN_DATA}", "${CLAUDE_PROJECT_DIR}", "${CLAUDE_PLUGIN_ROOT}"]
    }))
    .unwrap();
    let cmd = super::command(&hook, &json!({"cwd": "/"}), Some(&plugin)).unwrap().unwrap();
    let args: Vec<String> = cmd.as_std().get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    assert_eq!(cmd.as_std().get_program().to_string_lossy(), "/r/run");
    assert_eq!(args[0], "/d");
    assert_eq!(Some(args[1].clone()), env_of(&cmd, "CLAUDE_PROJECT_DIR"));
    assert_eq!(args[2], "/r");
    assert_eq!(env_of(&cmd, "CLAUDE_PLUGIN_ROOT").as_deref(), Some("/r"));
    assert_eq!(env_of(&cmd, "CLAUDE_PLUGIN_DATA").as_deref(), Some("/d"));
}

#[test]
fn plugin_substituted_value_is_not_expanded_again() {
    let plugin = plugin_with("/x/${CLAUDE_PLUGIN_DATA}", "/d");
    let hook: HookCommand = serde_json::from_value(json!({"command": "run", "args": ["${CLAUDE_PLUGIN_ROOT}"]})).unwrap();
    let cmd = super::command(&hook, &json!({"cwd": "/"}), Some(&plugin)).unwrap().unwrap();
    let args: Vec<String> = cmd.as_std().get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    assert_eq!(args, ["/x/${CLAUDE_PLUGIN_DATA}"]);
}

#[test]
fn plugin_shell_command_is_not_substituted_and_env_is_set() {
    let plugin = plugin_with("/r", "/d");
    let hook: HookCommand = serde_json::from_value(json!({"command": "echo ${CLAUDE_PLUGIN_ROOT}"})).unwrap();
    let cmd = super::command(&hook, &json!({"cwd": "/"}), Some(&plugin)).unwrap().unwrap();
    let args: Vec<String> = cmd.as_std().get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    assert_eq!(args, ["-c", "echo ${CLAUDE_PLUGIN_ROOT}"]);
    assert_eq!(env_of(&cmd, "CLAUDE_PLUGIN_ROOT").as_deref(), Some("/r"));
}
