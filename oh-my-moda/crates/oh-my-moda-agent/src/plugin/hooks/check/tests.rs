use super::*;
use serde_json::json;

const SECRET: &str = "sk-fake-secret";

/// 行內事件表（清單的 `hooks` 值）。
fn inline(table: Value) -> ManifestProblems {
    check_manifest(&json!({ "hooks": table }), "plugin.json")
}

fn stop(hook: Value) -> Value {
    json!({ "Stop": [{ "hooks": [hook] }] })
}

fn command(cmd: &str) -> Value {
    json!({ "type": "command", "command": cmd })
}

fn has_error(p: &ManifestProblems, needle: &str) -> bool {
    p.errors.iter().any(|e| e.contains(needle))
}

fn has_warning(p: &ManifestProblems, needle: &str) -> bool {
    p.warnings.iter().any(|w| w.contains(needle))
}

fn clean(p: &ManifestProblems) -> bool {
    p.errors.is_empty() && p.warnings.is_empty()
}

/// 建立暫存目錄並寫入 `files`（相對路徑）。
fn files(files: &[(&str, &str)]) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = t.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    t
}

#[test]
fn valid_events_and_hooks_pass() {
    assert!(clean(&inline(json!({ "PreToolUse": [{ "matcher": "Bash", "hooks": [command("a.sh")] }] }))));
    assert!(clean(&inline(stop(json!({ "type": "http", "url": "https://x.invalid" })))));
    assert!(clean(&inline(json!({}))));
}

#[test]
fn wrapper_inside_inline_table_is_unknown_event() {
    // 完整的清單內容是 {"hooks":{"hooks":{"Stop":[]}}}：外層 hooks 是清單鍵，內層 hooks 被當成事件名稱。
    let p = inline(json!({ "hooks": { "Stop": [] } }));
    assert!(has_error(&p, "hooks.hooks"), "{p:?}");
}

#[test]
fn unknown_event_gets_hint_only_for_case_difference() {
    assert!(has_error(&inline(json!({ "pretooluse": [] })), "正確名稱為 PreToolUse"));
    let p = inline(json!({ "Bogus": [] }));
    assert!(has_error(&p, "不是 Claude Code 的事件名稱") && !has_error(&p, "正確名稱"), "{p:?}");
}

#[test]
fn unsupported_claude_code_event_warns_only() {
    let p = inline(json!({ "Notification": [{ "hooks": [command("a.sh")] }] }));
    assert!(p.errors.is_empty() && has_warning(&p, "Notification"), "{p:?}");
}

#[test]
fn event_structure_errors() {
    assert!(has_error(&inline(json!({ "Stop": {} })), "必須是陣列"));
    assert!(has_error(&inline(json!({ "Stop": ["x"] })), "必須是物件"));
    assert!(has_error(&inline(json!({ "Stop": [{}] })), "缺少 hooks 陣列"));
    assert!(has_error(&inline(stop(json!(1))), "必須是物件"));
}

#[test]
fn hook_type_rules() {
    assert!(has_error(&inline(stop(json!({ "type": 5 }))), "Unknown hook type"));
    assert!(has_error(&inline(stop(json!({ "type": "wat" }))), "Unknown hook type"));
    let p = inline(stop(json!({ "type": "prompt", "prompt": "x" })));
    assert!(p.errors.is_empty() && has_warning(&p, "prompt"), "{p:?}");
    assert!(has_error(&inline(stop(json!({ "type": "command", "command": "  " }))), "command 類型缺少"));
    assert!(has_error(&inline(stop(json!({ "type": "command" }))), "command 類型缺少"));
    assert!(has_error(&inline(stop(json!({ "type": "http" }))), "url：Invalid"));
    assert!(clean(&inline(stop(json!({ "type": "http", "url": "https://x.invalid" })))));
}

#[test]
fn on_failure_must_be_continue_or_block() {
    let bad = inline(stop(json!({ "type": "command", "command": "a.sh", "onFailure": "maybe" })));
    assert!(has_error(&bad, "onFailure：必須是"), "{bad:?}");
    let ok = inline(stop(json!({ "type": "command", "command": "a.sh", "onFailure": "block" })));
    assert!(clean(&ok), "{ok:?}");
}

#[test]
fn args_must_be_string_array_for_command() {
    assert!(has_error(&inline(stop(json!({ "type": "command", "command": "a.sh", "args": null }))), "args 必須是字串陣列"));
    assert!(has_error(&inline(stop(json!({ "command": "a.sh", "args": "x" }))), "args 必須是字串陣列"));
    assert!(clean(&inline(stop(json!({ "command": "a.sh", "args": ["a", "b"] })))));
}

#[test]
fn invalid_timeout_warns() {
    let bad = inline(stop(json!({ "command": "a.sh", "timeout": -1 })));
    assert!(bad.errors.is_empty() && has_warning(&bad, "timeout 不合法"), "{bad:?}");
    assert!(clean(&inline(stop(json!({ "command": "a.sh", "timeout": 5 })))));
}

#[test]
fn onfailure_args_and_timeout_values_are_never_echoed() {
    let p = inline(stop(json!({
        "command": "a.sh",
        "onFailure": SECRET,
        "args": [SECRET, 1],
        "timeout": SECRET,
    })));
    assert!(has_error(&p, "onFailure") && has_error(&p, "args") && has_warning(&p, "timeout"), "{p:?}");
    for line in p.errors.iter().chain(&p.warnings) {
        assert!(!line.contains(SECRET), "{line}");
    }
}

#[test]
fn messages_never_echo_secret() {
    let p = inline(json!({
        "Bogus": [{ "hooks": [{ "type": "command", "command": SECRET }] }],
        "Stop": [{ "hooks": [
            { "type": "command", "command": format!("{SECRET} ${{CLAUDE_PLUGIN_ROOT}}/x") },
            { "type": "http", "url": "", "headers": { "k": SECRET } },
            { "type": "wat", "url": SECRET },
        ] }],
        "SessionStart": [{ "hooks": [{ "type": "http", "url": SECRET }] }],
    }));
    assert!(!p.errors.is_empty() && !p.warnings.is_empty());
    for line in p.errors.iter().chain(&p.warnings) {
        assert!(!line.contains(SECRET), "{line}");
    }
}

#[test]
fn unquoted_root_is_detected_only_outside_quotes() {
    assert!(has_unquoted_root("${CLAUDE_PLUGIN_ROOT}/a.sh"));
    assert!(has_unquoted_root("$CLAUDE_PLUGIN_ROOT/a.sh"));
    assert!(has_unquoted_root(r#"echo \" ${CLAUDE_PLUGIN_ROOT}"#));
    assert!(!has_unquoted_root(r#""${CLAUDE_PLUGIN_ROOT}"/a.sh"#));
    assert!(!has_unquoted_root(r#""${CLAUDE_PLUGIN_ROOT}/a b.sh""#));
    assert!(!has_unquoted_root("'${CLAUDE_PLUGIN_ROOT}'/a.sh"));
    assert!(!has_unquoted_root("$CLAUDE_PLUGIN_ROOTX/a.sh"));
    assert!(!has_unquoted_root("run.sh"));
}

#[test]
fn quote_warning_depends_on_args() {
    let warn = |hook: Value| has_warning(&inline(stop(hook)), "沒有加引號");
    assert!(warn(command("${CLAUDE_PLUGIN_ROOT}/a.sh")));
    assert!(!warn(command("\"${CLAUDE_PLUGIN_ROOT}/a b.sh\"")));
    assert!(!warn(json!({ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/a.sh", "args": [] })));
}

#[test]
fn inline_manifest_paths_must_start_with_dot_slash_and_are_not_opened() {
    assert!(has_error(&check_manifest(&json!({ "hooks": "hooks/x.json" }), "plugin.json"), "./ 開頭"));
    assert!(has_error(&check_manifest(&json!({ "hooks": ["./a.json", "b.json"] }), "plugin.json"), "./ 開頭"));
    assert!(clean(&check_manifest(&json!({ "hooks": "./missing.json" }), "plugin.json")));
}

#[test]
fn manifest_type_errors_are_left_to_manifest_rs() {
    assert!(clean(&check_manifest(&json!({ "hooks": 5 }), "plugin.json")));
}

#[test]
fn missing_default_file_is_not_an_error() {
    let t = files(&[("skills/a/SKILL.md", "x")]);
    assert!(clean(&check_dir(t.path())));
    assert!(!has_hook_file(t.path()));
}

#[test]
fn invalid_json_reports_file_and_line() {
    let t = files(&[("hooks/hooks.json", "{\n  \"hooks\": x\n}")]);
    let p = check_dir(t.path());
    assert!(has_error(&p, "hooks/hooks.json") && has_error(&p, "line 2"), "{p:?}");
}

#[test]
fn hooks_json_top_level_rules() {
    let not_object = files(&[("hooks/hooks.json", "[]")]);
    assert!(has_error(&check_dir(not_object.path()), "最外層必須是物件"));
    let unwrapped = files(&[("hooks/hooks.json", r#"{"PreToolUse":[]}"#)]);
    assert!(has_error(&check_dir(unwrapped.path()), "缺少 hooks 鍵"));
    let not_table = files(&[("hooks/hooks.json", r#"{"hooks":[]}"#)]);
    assert!(has_error(&check_dir(not_table.path()), "hooks 必須是物件"));
}

#[test]
fn manifest_path_that_is_missing_or_escapes_is_an_error() {
    let missing = files(&[(".claude-plugin/plugin.json", r#"{"name":"p","hooks":"./x.json"}"#)]);
    assert!(has_error(&check_dir(missing.path()), "不存在"));
    let escape = files(&[
        ("p/.claude-plugin/plugin.json", r#"{"name":"p","hooks":"./../outside.json"}"#),
        ("outside.json", r#"{"hooks":{}}"#),
    ]);
    assert!(has_error(&check_dir(&escape.path().join("p")), "解析後在外掛目錄外"));
}

#[test]
fn same_file_is_checked_once() {
    let t = files(&[
        ("hooks/hooks.json", r#"{"hooks":{"Bogus":[]}}"#),
        (".claude-plugin/plugin.json", r#"{"name":"p","hooks":"./hooks/hooks.json"}"#),
    ]);
    assert_eq!(check_dir(t.path()).errors.len(), 1);
}

#[test]
fn all_hook_sources_are_checked_together() {
    let t = files(&[
        ("extra.json", r#"{"hooks":{"Stop":[{"hooks":[{"type":"wat"}]}]}}"#),
        ("hooks/hooks.json", r#"{"hooks":{"PreToolUse":[]}}"#),
        (".claude-plugin/plugin.json", r#"{"name":"p","hooks":["./extra.json",{"Stop":[]}]}"#),
    ]);
    let p = check_dir(t.path());
    assert_eq!(p.errors.len(), 1, "{p:?}");
    assert!(has_error(&p, "Unknown hook type"), "{p:?}");
}

#[test]
fn external_default_symlink_is_checked_by_content() {
    let outside = files(&[("h.json", r#"{"hooks":{"Bogus":[]}}"#)]);
    let t = files(&[]);
    std::fs::create_dir_all(t.path().join("hooks")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("h.json"), t.path().join(DEFAULT_FILE)).unwrap();
    let p = check_dir(t.path());
    assert!(has_error(&p, "不是 Claude Code 的事件名稱") && !has_error(&p, "解析後"), "{p:?}");
}
