//! SA-307 第 2 批（REQ-289 FR-289-02、AC-289-03）：設定檔的權限模式無效時只退回這個鍵。
#![cfg(unix)]

use crate::d114_support::{Sandbox, RUN_MKDIR};

const SETTINGS: &str = "home/.ommd/settings.json";
const INVALID: &str = "permissions.defaultMode：Invalid value. Expected one of: \"acceptEdits\", \"auto\", \
                       \"bypassPermissions\", \"default\", \"dontAsk\", \"plan\"";

/// 模型要求 `mkdir`；回傳（是否執行、stdout、stderr）。
fn run(permissions: &str) -> (bool, String, String) {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    sb.write(SETTINGS, &format!(r#"{{"permissions":{permissions}}}"#));
    let run = sb.run(&["-p", RUN_MKDIR]);
    assert!(!sb.requests().is_empty(), "沒有送出請求：{}", run.stderr);
    (sb.made().exists(), run.stdout, run.stderr)
}

/// 同檔的 allow 與 deny 照常採用；沒有規則時以 `default` 處理，不會放行。
#[test]
fn rules_apply_and_the_mode_is_default() {
    for (permissions, expected) in [
        (r#"{"defaultMode":"bogus","allow":["Bash(mkdir:*)"]}"#, true),
        (r#"{"defaultMode":"bogus","allow":["Bash(mkdir:*)"],"deny":["Bash(mkdir:*)"]}"#, false),
        (r#"{"defaultMode":"bogus"}"#, false),
    ] {
        let (made, stdout, stderr) = run(permissions);
        assert_eq!(made, expected, "{permissions}：{stderr}");
        assert_eq!(stderr.matches(INVALID).count(), 1, "{permissions}：{stderr}");
        assert!(!stdout.contains("Invalid value"), "{stdout}");
    }
    let (made, _, stderr) = run(r#"{"defaultMode":"bypassPermissions"}"#);
    assert!(made && !stderr.contains("Invalid value"), "對照：有效的模式照常生效：{stderr}");
}

/// `ommd doctor` 在 `Invalid settings` 之下列出檔案、鍵名與可用的值；沒有問題時沒有這一段。
#[test]
fn doctor_lists_the_file_and_the_choices() {
    let mut sb = Sandbox::new();
    sb.env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1");
    sb.trust(&["proj"]);
    sb.write(SETTINGS, r#"{"permissions":{"defaultMode":"plan"}}"#);
    let run = sb.run(&["doctor"]);
    assert!(run.stdout.contains("Agent files") && !run.stdout.contains("Invalid settings"), "{}", run.stdout);

    sb.write("proj/.claude/settings.json", r#"{"permissions":{"defaultMode":"bogus"}}"#);
    let run = sb.run(&["doctor"]);
    let section = run.stdout.split("\nInvalid settings\n").nth(1).unwrap_or_else(|| panic!("{}", run.stdout));
    let line = section.lines().next().unwrap();
    assert!(line.starts_with("- ") && line.contains(".claude/settings.json") && line.contains(INVALID), "{line}");
    assert_eq!(run.stdout.matches("Invalid value").count(), 1, "{}", run.stdout);
    assert_eq!(run.code, Some(0));
}
