//! 外掛 hook 的來源匹配與執行前檢查（SA-348 裁決 1、3、4、5、6）。
use super::*;
use oh_my_moda_config::settings::{HookCommand, HookMatcher, Settings};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

fn cmd(v: Value) -> HookCommand {
    serde_json::from_value(v).unwrap()
}

fn plugin(name: &str, root: &Path, groups: Vec<(&str, Value)>) -> PluginHooks {
    PluginHooks {
        name: name.to_string(),
        root: root.to_path_buf(),
        data_dir: Some(root.join("data")),
        groups: groups
            .into_iter()
            .map(|(event, g)| (event.to_string(), serde_json::from_value::<HookMatcher>(g).unwrap()))
            .collect(),
        keep_alive: Arc::new(()),
    }
}

fn settings(pre: Value) -> Settings {
    Settings { hooks: serde_json::from_value(json!({ "PreToolUse": pre })).unwrap(), ..Default::default() }
}

/// (命令, 來源外掛) 的清單，供比對順序與來源。
fn sources(hooks: &[Matched]) -> Vec<(String, Option<String>)> {
    hooks.iter().map(|m| (m.hook.command.clone(), m.plugin_name().map(str::to_string))).collect()
}

fn pair(command: &str, plugin: Option<&str>) -> (String, Option<String>) {
    (command.to_string(), plugin.map(str::to_string))
}

#[test]
fn settings_come_first_then_plugins_in_load_order() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks::new(settings(json!([{"matcher": "Bash", "hooks": [{"command": "s1"}]}]))).with_plugins(vec![
        plugin("A", dir.path(), vec![("PreToolUse", json!({"matcher": "Bash", "hooks": [{"command": "a1"}]}))]),
        plugin("B", dir.path(), vec![("PreToolUse", json!({"matcher": "*", "hooks": [{"command": "b1"}]}))]),
    ]);
    assert_eq!(
        sources(&hooks.matching_hooks("PreToolUse", "Bash")),
        [pair("s1", None), pair("a1", Some("A")), pair("b1", Some("B"))]
    );
}

#[test]
fn plugin_matcher_filters_by_tool_name() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks::new(Settings::default()).with_plugins(vec![plugin(
        "A",
        dir.path(),
        vec![("PreToolUse", json!({"matcher": "Read", "hooks": [{"command": "r"}]}))],
    )]);
    assert!(hooks.matching_hooks("PreToolUse", "Bash").is_empty());
    assert_eq!(sources(&hooks.matching_hooks("PreToolUse", "Read")), [pair("r", Some("A"))]);
}

#[test]
fn same_command_is_kept_across_settings_and_plugins_and_between_plugins() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks::new(settings(json!([{"matcher": "*", "hooks": [{"command": "same"}]}]))).with_plugins(vec![
        plugin("A", dir.path(), vec![("PreToolUse", json!({"matcher": "*", "hooks": [{"command": "same"}]}))]),
        plugin("B", dir.path(), vec![("PreToolUse", json!({"matcher": "*", "hooks": [{"command": "same"}]}))]),
    ]);
    assert_eq!(
        sources(&hooks.matching_hooks("PreToolUse", "Bash")),
        [pair("same", None), pair("same", Some("A")), pair("same", Some("B"))]
    );
}

#[test]
fn a_plugin_hook_written_under_two_matchers_runs_once() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks::new(Settings::default()).with_plugins(vec![plugin(
        "A",
        dir.path(),
        vec![
            ("PreToolUse", json!({"matcher": "Bash", "hooks": [{"command": "x"}]})),
            ("PreToolUse", json!({"matcher": "*", "hooks": [{"command": "x"}]})),
        ],
    )]);
    assert_eq!(sources(&hooks.matching_hooks("PreToolUse", "Bash")), [pair("x", Some("A"))]);
}

#[test]
fn precheck_refuses_a_missing_root_and_user_config_placeholders() {
    let dir = tempfile::tempdir().unwrap();
    let missing = plugin("P", &dir.path().join("gone"), vec![]);
    let err = plugin::precheck(&cmd(json!({"command": "x"})), &missing).unwrap_err();
    assert!(err.contains("does not exist"), "{err}");

    let ok = plugin("P", dir.path(), vec![]);
    let err = plugin::precheck(&cmd(json!({"command": "echo ${user_config.token}"})), &ok).unwrap_err();
    assert!(err.contains("user_config"), "{err}");
    let err = plugin::precheck(&cmd(json!({"command": "x", "args": ["${user_config.token}"]})), &ok).unwrap_err();
    assert!(err.contains("user_config"), "{err}");
}

#[test]
fn precheck_refuses_without_home_and_creates_a_private_data_dir() {
    let dir = tempfile::tempdir().unwrap();
    let mut p = plugin("P", dir.path(), vec![]);
    p.data_dir = None;
    let err = plugin::precheck(&cmd(json!({"command": "x"})), &p).unwrap_err();
    assert!(err.contains("home directory unknown"), "{err}");

    let http: HookCommand = cmd(json!({"type": "http", "url": "http://127.0.0.1/"}));
    plugin::precheck(&http, &p).expect("http hook 不需要資料目錄");

    p.data_dir = Some(dir.path().join("data/p"));
    plugin::precheck(&cmd(json!({"command": "x"})), &p).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(dir.path().join("data/p")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}

/// D-188：外掛的 `Interrupt` hook 以 matcher 比對中斷來源；`Stop` 不套用 matcher。
#[test]
fn plugin_interrupt_matcher_filters_by_source() {
    let dir = tempfile::tempdir().unwrap();
    let hooks = Hooks::new(Settings::default()).with_plugins(vec![plugin(
        "A",
        dir.path(),
        vec![
            ("Interrupt", json!({"matcher": "user", "hooks": [{"command": "u"}]})),
            ("Interrupt", json!({"matcher": "session|system", "hooks": [{"command": "s"}]})),
            ("Interrupt", json!({"matcher": "^sys", "hooks": [{"command": "r"}]})),
            ("Stop", json!({"matcher": "user", "hooks": [{"command": "stop"}]})),
        ],
    )]);
    assert_eq!(sources(&hooks.matching_hooks("Interrupt", "user")), [pair("u", Some("A"))]);
    assert_eq!(sources(&hooks.matching_hooks("Interrupt", "session")), [pair("s", Some("A"))]);
    assert_eq!(sources(&hooks.matching_hooks("Interrupt", "system")), [pair("s", Some("A")), pair("r", Some("A"))]);
    assert_eq!(sources(&hooks.matching_hooks("Stop", "")), [pair("stop", Some("A"))]);
}
