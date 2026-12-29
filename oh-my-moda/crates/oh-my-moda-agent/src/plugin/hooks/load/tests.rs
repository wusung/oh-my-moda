use super::*;
use serde_json::json;

const SECRET: &str = "sk-fake-secret";

/// 建立 `<tmp>/plugin`，寫入各檔（路徑相對外掛目錄）；回傳暫存目錄（須保留）與外掛路徑。
fn plugin(files: &[(&str, String)]) -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("plugin");
    std::fs::create_dir_all(&root).unwrap();
    for (rel, content) in files {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    (tmp, root)
}

fn stop(command: &str) -> String {
    json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": command}]}]}}).to_string()
}

/// `來源|事件|matcher|command`，依載入順序。
fn list(loaded: &Loaded) -> Vec<String> {
    loaded
        .hooks
        .iter()
        .flat_map(|h| h.group.hooks.iter().map(move |c| format!("{}|{}|{}|{}", h.source, h.event, h.group.matcher, c.command)))
        .collect()
}

#[test]
fn no_hook_sources_loads_nothing() {
    let (_tmp, root) = plugin(&[]);
    assert_eq!(load(&root).unwrap(), Loaded::default());
}

#[test]
fn default_file_comes_before_manifest_and_every_manifest_form_is_read() {
    let extra = json!({"hooks": {"Stop": [{"matcher": "Bash", "hooks": [{"command": "extra"}]}]}}).to_string();
    let manifest = json!({"hooks": ["./extra.json", {"PreToolUse": [{"hooks": [{"command": "inline"}]}]}]}).to_string();
    let (_tmp, root) = plugin(&[
        ("hooks/hooks.json", stop("default")),
        ("extra.json", extra),
        ("plugin.json", manifest),
    ]);
    let loaded = load(&root).unwrap();
    assert_eq!(
        list(&loaded),
        ["hooks/hooks.json|Stop|*|default", "./extra.json|Stop|Bash|extra", "plugin.json|PreToolUse|*|inline"]
    );
    assert!(loaded.problems.is_empty());
}

#[test]
fn same_file_and_identical_hooks_load_once_within_one_plugin() {
    let manifest = json!({"hooks": [
        "./hooks/hooks.json",
        {"Stop": [
            {"hooks": [{"command": "a"}, {"command": "b"}]},
            {"matcher": "Bash", "hooks": [{"command": "a"}]},
        ]},
    ]})
    .to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", stop("a")), ("plugin.json", manifest)]);
    assert_eq!(
        list(&load(&root).unwrap()),
        ["hooks/hooks.json|Stop|*|a", "plugin.json|Stop|*|b", "plugin.json|Stop|Bash|a"]
    );
}

#[test]
fn guard_event_errors_fail_the_whole_plugin() {
    let bad_type = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string();
    let outside_hooks = json!({"PreToolUse": [{"hooks": [{"command": "x"}]}]}).to_string();
    let bad_args = json!({"hooks": {"PermissionRequest": [{"hooks": [{"command": "x", "args": "nope"}]}]}}).to_string();
    let bad_table = json!({"hooks": {"PreToolUse": "nope"}}).to_string();
    let cases: Vec<Vec<(&str, String)>> = vec![
        vec![("hooks/hooks.json", bad_type)],
        vec![("hooks/hooks.json", outside_hooks.clone())],
        vec![("hooks/hooks.json", bad_args)],
        vec![("hooks/hooks.json", bad_table)],
        vec![("plugin.json", json!({"hooks": "hooks/x.json"}).to_string()), ("hooks/x.json", stop("x"))],
        vec![("plugin.json", json!({"hooks": 1}).to_string())],
        vec![("plugin.json", json!({"hooks": ["./x.json", 1]}).to_string()), ("x.json", stop("x"))],
        vec![("plugin.json", json!({"hooks": "./x.json"}).to_string()), ("x.json", outside_hooks)],
    ];
    for files in cases {
        let (_tmp, root) = plugin(&files);
        assert!(load(&root).is_err(), "{files:?}");
    }
}

#[test]
fn other_errors_skip_only_the_failing_entry() {
    let hooks = json!({"hooks": {
        "Stop": [
            {"hooks": [{"type": "bogus"}, {"command": "ok"}]},
            {"hooks": "nope"},
        ],
        "NoSuchEvent": [{"hooks": [{"command": "x"}]}],
        "SessionStart": [{"hooks": [{"command": "kept"}]}],
        "UserPromptSubmit": "nope",
    }})
    .to_string();
    let manifest = json!({"hooks": ["./missing.json", "./../escape.json"]}).to_string();
    let (tmp, root) = plugin(&[("hooks/hooks.json", hooks), ("plugin.json", manifest)]);
    std::fs::write(tmp.path().join("escape.json"), stop("escaped")).unwrap();
    let loaded = load(&root).unwrap();
    // SessionStart 目前不支援（FR-311-13）：略過並警告，不執行；Stop 照常載入。
    assert_eq!(list(&loaded), ["hooks/hooks.json|Stop|*|ok"]);
    assert_eq!(loaded.problems.len(), 7, "{:?}", loaded.problems);
    assert!(loaded.problems.iter().all(|p| p.skipped));
}

/// 已知但不支援的類型（prompt）：PreToolUse 只略過該筆，同組的 command 照常載入；訊息不含「Unknown hook type」。
#[test]
fn known_unsupported_type_is_skipped_and_the_rest_loads() {
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [
        {"type": "prompt", "prompt": "x"},
        {"command": "ok"},
    ]}]}})
    .to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["hooks/hooks.json|PreToolUse|*|ok"]);
    assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
    assert!(loaded.problems[0].reason.contains("不支援"), "{:?}", loaded.problems);
    assert!(!loaded.problems[0].reason.contains("Unknown hook type"), "{:?}", loaded.problems);
    assert!(loaded.problems[0].skipped);
}

/// 已知但不支援的 prompt hook：PreToolUse 且 onFailure 為 block 時保留（執行端會擋下），並警告。
#[test]
fn unsupported_pretooluse_hook_with_block_is_kept_and_warned() {
    let hooks = json!({"hooks": {"PreToolUse": [{"hooks": [
        {"type": "prompt", "prompt": "x", "onFailure": "block"},
    ]}]}})
    .to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["hooks/hooks.json|PreToolUse|*|"], "保留以擋下動作");
    assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
    assert!(!loaded.problems[0].skipped, "仍載入（不略過）");
    assert!(loaded.problems[0].reason.contains("onFailure 為 block"), "{:?}", loaded.problems);
}

/// 已知但不支援的類型在非守門事件：略過，不保留。
#[test]
fn unsupported_stop_hook_with_block_is_still_skipped() {
    let hooks = json!({"hooks": {"Stop": [{"hooks": [
        {"type": "agent", "onFailure": "block"},
    ]}]}})
    .to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert!(list(&loaded).is_empty());
    assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
    assert!(loaded.problems[0].skipped);
}

/// 不明類型（bogus）：PreToolUse 整個外掛不載入；Stop 只略過該筆。
#[test]
fn unknown_type_fails_guard_events_and_skips_others() {
    let pre = json!({"hooks": {"PreToolUse": [{"hooks": [{"type": "bogus"}]}]}}).to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", pre)]);
    assert!(load(&root).is_err());

    let stop = json!({"hooks": {"Stop": [{"hooks": [{"type": "bogus"}, {"command": "s"}]}]}}).to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", stop)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["hooks/hooks.json|Stop|*|s"]);
    assert!(loaded.problems.iter().any(|p| p.reason.contains("Unknown hook type")), "{:?}", loaded.problems);
}

/// 格式正確的 PermissionRequest（不支援的守門事件）：只警告不保留；同檔的 Stop 照常載入（SA-348 lead 補測）。
#[test]
fn well_formed_permission_request_is_warned_and_dropped() {
    let hooks = json!({"hooks": {
        "PermissionRequest": [{"hooks": [{"command": "p"}]}],
        "Stop": [{"hooks": [{"command": "s"}]}],
    }})
    .to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["hooks/hooks.json|Stop|*|s"]);
    assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
    assert!(loaded.problems[0].reason.contains("目前不支援"), "{:?}", loaded.problems);
}

#[test]
fn broken_default_file_is_skipped_and_manifest_still_loads() {
    let manifest = json!({"hooks": {"Stop": [{"hooks": [{"command": "m"}]}]}}).to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", "{".into()), ("plugin.json", manifest)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["plugin.json|Stop|*|m"]);
    assert_eq!(loaded.problems.len(), 1);
    assert!(loaded.problems[0].reason.starts_with("JSON 語法錯誤"));
}

#[test]
fn invalid_args_skip_the_hook_instead_of_running_only_the_command() {
    let hooks = json!({"hooks": {"Stop": [{"hooks": [{"command": SECRET, "args": "x"}]}]}}).to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert!(loaded.hooks.is_empty());
    assert_eq!(loaded.problems.len(), 1);
    assert!(!format!("{loaded:?}").contains(SECRET), "problems must not echo hook content");
}

#[test]
fn invalid_timeout_keeps_the_hook() {
    let hooks = json!({"hooks": {"Stop": [{"hooks": [{"command": "c", "timeout": "x"}]}]}}).to_string();
    let (_tmp, root) = plugin(&[("hooks/hooks.json", hooks)]);
    let loaded = load(&root).unwrap();
    assert_eq!(list(&loaded), ["hooks/hooks.json|Stop|*|c"]);
    assert_eq!(loaded.problems.len(), 1);
    assert!(!loaded.problems[0].skipped);
}

#[cfg(unix)]
#[test]
fn symlinked_default_file_outside_the_plugin_still_loads() {
    let (tmp, root) = plugin(&[]);
    let target = tmp.path().join("elsewhere.json");
    std::fs::write(&target, stop("linked")).unwrap();
    std::fs::create_dir_all(root.join("hooks")).unwrap();
    std::os::unix::fs::symlink(&target, root.join("hooks/hooks.json")).unwrap();
    assert_eq!(list(&load(&root).unwrap()), ["hooks/hooks.json|Stop|*|linked"]);
}
