use super::*;
use serde_json::{Value, json};

fn warn(hooks: Value) -> Vec<String> {
    unsupported_warnings(Path::new("/x/settings.json"), &serde_json::from_value(hooks).unwrap())
}

#[test]
fn lists_are_sorted_and_disjoint() {
    let supported: Vec<&str> = SUPPORTED.iter().map(|(name, _)| *name).collect();
    assert!(supported.is_sorted() && UNSUPPORTED.is_sorted());
    assert!(UNSUPPORTED.iter().all(|name| !is_supported(name)));
    assert_eq!(supported.len() + UNSUPPORTED.len(), 35, "Claude Code 文件列出 35 個事件");
}

#[test]
fn one_line_per_event_with_total_count() {
    let hook = json!({"command": "SECRET"});
    let got = warn(json!({
        "Typo": [{"hooks": [hook]}],
        "Notification": [{"hooks": [hook, hook]}, {"matcher": "SECRET", "hooks": [hook]}],
        "Stop": [{"hooks": [hook]}],
        "SessionStart": [{"hooks": []}],
        "Setup": []
    }));
    assert_eq!(got, [
        "/x/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (3 hook(s)).",
        "/x/settings.json: hooks.Typo: unknown hook event (possible typo); its hooks will not run (1 hook(s)).",
    ]);
}

#[test]
fn suggests_names_that_differ_only_in_case_or_invisible_characters() {
    assert_eq!(similar("STOP"), Some("Stop"));
    assert_eq!(similar("userpromptsubmit"), Some("UserPromptSubmit"));
    assert_eq!(similar("PreToolUse "), Some("PreToolUse"));
    assert_eq!(similar("Stop\u{200b}"), Some("Stop"));
    assert_eq!(similar("Stopp"), None);
}

/// 其他帶有事件名稱的警告（欄位錯誤、`timeout`）也不得輸出控制字元。
#[test]
fn other_hook_warnings_use_the_safe_name() {
    let mut v = json!({"hooks": {"E\u{1b}[2J": [{"hooks": [{"type": "foo"}, {"command": "x", "timeout": 0}]}]}});
    let failures = crate::settings::hook_on_failure::drop_invalid(v.as_object_mut().unwrap());
    assert!(failures.len() == 1 && failures[0].starts_with("hooks.E[2J.0.hooks.0.type："), "{failures:?}");
    let timeouts = crate::settings::hook_command::timeout_warnings(&serde_json::from_value(v["hooks"].take()).unwrap());
    assert!(timeouts.len() == 1 && timeouts[0].starts_with("hooks.E[2J："), "{timeouts:?}");
}

#[test]
fn display_name_is_safe_and_bounded() {
    assert_eq!(display_name("a\u{1b}[31m\n\u{9b}\u{202e}b"), "a[31mb");
    assert_eq!(display_name(&"é".repeat(MAX_NAME)), "é".repeat(MAX_NAME));
    assert_eq!(display_name(&"é".repeat(MAX_NAME + 1)), "é".repeat(MAX_NAME) + "...");
}
