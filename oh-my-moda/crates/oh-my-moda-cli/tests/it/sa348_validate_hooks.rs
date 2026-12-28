//! SA-348（REQ-311 FR-311-26、AC-311-03、AC-311-20）：`plugin validate` 檢查外掛附的 hook。
#![cfg(target_os = "linux")]

#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::{Run, Sandbox};
use serde_json::json;
use std::os::unix::fs::symlink;
use std::process::Command;

const SECRET: &str = "sk-fake-secret";
const STOP: &str = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"a.sh"}]}]}}"#;

/// `proj/p`：技能加上指定的檔案（相對於外掛根目錄）。
fn plugin_with(s: &Sandbox, files: &[(&str, &str)]) -> String {
    let dir = s.plugin("p");
    for (rel, text) in files {
        s.put(&format!("proj/p/{rel}"), text);
    }
    dir
}

fn validate(s: &Sandbox, path: &str, extra: &[&str]) -> Run {
    s.ommd(&[&["plugin", "validate", path], extra].concat())
}

/// 結束碼 1 且 stderr 含 `PLG_VALIDATE_HOOK` 與 `needle`（原因文字）。
fn expect_hook_error(run: Run, needle: &str) {
    let run = run.code(1);
    assert!(run.stderr.contains("PLG_VALIDATE_HOOK") && run.stderr.contains(needle), "want {needle:?}\n{}", run.stderr);
}

/// `proj/p/.claude-plugin/plugin.json`，`hooks` 值原樣寫入。
fn manifest(hooks: &str) -> String {
    format!(r#"{{"name":"p","hooks":{hooks}}}"#)
}

#[test]
fn sa348_bad_json_names_file_and_position() {
    let s = Sandbox::new();
    let dir = plugin_with(&s, &[("hooks/hooks.json", "{\n  \"hooks\": x\n}")]);
    let run = validate(&s, &dir, &[]).code(1);
    assert!(run.stderr.contains("hooks/hooks.json") && run.stderr.contains("line 2"), "{}", run.stderr);
}

#[test]
fn sa348_unquoted_root_warns_and_strict_fails() {
    let s = Sandbox::new();
    let cmd = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"${CLAUDE_PLUGIN_ROOT}/a.sh"}]}]}}"#;
    let dir = plugin_with(&s, &[("hooks/hooks.json", cmd)]);
    let run = validate(&s, &dir, &[]).code(0);
    assert!(run.stderr.contains("warning") && run.stderr.contains("沒有加引號"), "{}", run.stderr);
    validate(&s, &dir, &["--strict"]).code(1);
}

#[test]
fn sa348_hook_only_plugin_passes() {
    let s = Sandbox::new();
    s.put("proj/h/hooks/hooks.json", STOP);
    validate(&s, &s.path("proj/h"), &[]).code(0);
}

#[test]
fn sa348_no_skill_and_no_hook_still_fails() {
    let s = Sandbox::new();
    s.put("proj/e/readme.txt", "x");
    validate(&s, &s.path("proj/e"), &[]).code(1);
}

#[test]
fn sa348_manifest_path_rules() {
    for (hooks, needle) in [
        (r#""hooks/x.json""#, "必須以 ./ 開頭"),
        (r#""./../outside.json""#, "在外掛目錄外"),
        (r#""./missing.json""#, "不存在"),
    ] {
        let s = Sandbox::new();
        s.put("proj/outside.json", STOP);
        let dir = plugin_with(&s, &[(".claude-plugin/plugin.json", &manifest(hooks))]);
        expect_hook_error(validate(&s, &dir, &[]), needle);
    }
}

#[test]
fn sa348_manifest_path_to_existing_hooks_file_passes() {
    let s = Sandbox::new();
    let dir = plugin_with(
        &s,
        &[
            ("hooks/hooks.json", STOP),
            (".claude-plugin/plugin.json", &manifest(r#""./hooks/hooks.json""#)),
        ],
    );
    validate(&s, &dir, &[]).code(0);
}

#[test]
fn sa348_external_symlink_is_rejected_for_manifest_but_not_default_file() {
    let s = Sandbox::new();
    s.put("proj/outside.json", STOP);
    let dir = plugin_with(&s, &[(".claude-plugin/plugin.json", &manifest(r#""./link.json""#))]);
    symlink(s.path("proj/outside.json"), s.path("proj/p/link.json")).unwrap();
    expect_hook_error(validate(&s, &dir, &[]), "在外掛目錄外");

    let s = Sandbox::new();
    s.put("proj/outside.json", STOP);
    let dir = plugin_with(&s, &[]);
    std::fs::create_dir_all(s.path("proj/p/hooks")).unwrap();
    symlink(s.path("proj/outside.json"), s.path("proj/p/hooks/hooks.json")).unwrap();
    validate(&s, &dir, &[]).code(0);
}

#[test]
fn sa348_event_and_wrapper_rules() {
    let s = Sandbox::new();
    let dir = plugin_with(&s, &[("hooks/hooks.json", r#"{"PreToolUse":[]}"#)]);
    expect_hook_error(validate(&s, &dir, &[]), "缺少 hooks 鍵");

    let s = Sandbox::new();
    let dir = plugin_with(&s, &[("hooks/hooks.json", r#"{"hooks":{"Bogus":[]}}"#)]);
    expect_hook_error(validate(&s, &dir, &[]), "不是 Claude Code 的事件名稱");

    let s = Sandbox::new();
    let dir = plugin_with(&s, &[(".claude-plugin/plugin.json", &manifest(r#"{"hooks":{"Stop":[]}}"#))]);
    expect_hook_error(validate(&s, &dir, &[]), "hooks.hooks");

    let s = Sandbox::new();
    let dir = plugin_with(&s, &[("hooks/hooks.json", r#"{"hooks":{"PostToolUse":[]}}"#)]);
    let run = validate(&s, &dir, &[]).code(0);
    assert!(run.stderr.contains("PostToolUse"), "{}", run.stderr);
}

#[test]
fn sa348_invalid_on_failure_and_args_fail() {
    let s = Sandbox::new();
    let hook = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "a.sh", "onFailure": "maybe"}]}]}});
    let dir = plugin_with(&s, &[("hooks/hooks.json", &hook.to_string())]);
    expect_hook_error(validate(&s, &dir, &[]), "onFailure");

    let s = Sandbox::new();
    let hook = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "a.sh", "args": null}]}]}});
    let dir = plugin_with(&s, &[("hooks/hooks.json", &hook.to_string())]);
    expect_hook_error(validate(&s, &dir, &[]), "args 必須是字串陣列");
}

#[test]
fn sa348_secret_is_never_printed() {
    let s = Sandbox::new();
    let bad = json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": SECRET, "onFailure": SECRET}]}]}});
    let dir = plugin_with(&s, &[("hooks/hooks.json", &bad.to_string())]);
    let run = validate(&s, &dir, &[]).code(1);
    assert!(run.stderr.contains("onFailure"), "{}", run.stderr);
    assert!(!run.all().contains(SECRET), "{}", run.all());

    let s = Sandbox::new();
    let warn = json!({"hooks": {"PostToolUse": [{"hooks": [
        {"type": "command", "command": format!("{SECRET} ${{CLAUDE_PLUGIN_ROOT}}/x")},
    ]}]}});
    let dir = plugin_with(&s, &[("hooks/hooks.json", &warn.to_string())]);
    let run = validate(&s, &dir, &[]).code(0);
    assert!(run.stderr.contains("warning"), "{}", run.stderr);
    assert!(!run.all().contains(SECRET), "{}", run.all());
}

#[test]
fn sa348_named_pipe_fails_without_hanging() {
    let s = Sandbox::new();
    let dir = plugin_with(&s, &[]);
    std::fs::create_dir_all(s.path("proj/p/hooks")).unwrap();
    let made = Command::new("mkfifo").arg(s.path("proj/p/hooks/hooks.json")).status().unwrap();
    assert!(made.success());
    expect_hook_error(validate(&s, &dir, &[]), "不是一般檔案");
}

#[test]
fn sa348_plugin_dir_still_warns_d201() {
    let s = Sandbox::new();
    let dir = plugin_with(&s, &[("hooks/hooks.json", STOP)]);
    let run = s.ommd(&["-p", "go", "--permission-mode", "bypassPermissions", "--plugin-dir", &dir]);
    assert!(run.stderr.contains("ommd does not run plugin hooks"), "{}", run.stderr);
}
