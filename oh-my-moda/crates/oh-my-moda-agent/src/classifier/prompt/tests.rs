use super::*;
use serde_json::json;

#[test]
fn prompt_contains_full_bash_command() {
    let p = build_classifier_prompt("bash", &json!({"command": "git push --force origin main"}), &[]);
    assert!(p.contains("git push --force origin main"), "{p}");
    assert!(p.contains("Tool: bash"), "{p}");
}

#[test]
fn prompt_differs_between_dangerous_and_harmless_commands() {
    let push = build_classifier_prompt("bash", &json!({"command": "git push --force origin main"}), &[]);
    let ls = build_classifier_prompt("bash", &json!({"command": "ls"}), &[]);
    assert!(ls.contains(r#"{"command":"ls"}"#), "{ls}");
    assert_ne!(push, ls);
}

#[test]
fn long_args_are_truncated_with_marker() {
    let long = "x".repeat(MAX_ARGS_CHARS * 2);
    let args = json!({"command": long});
    let full_len = serde_json::to_string(&args).unwrap().chars().count();
    let rendered = render_args(&args);
    let marker = truncation_marker(full_len - MAX_ARGS_CHARS);
    assert!(rendered.ends_with(&marker), "missing marker: …{}", &rendered[rendered.len() - 60..]);
    assert!(rendered.chars().count() <= MAX_ARGS_CHARS + marker.chars().count());
    let prompt = build_classifier_prompt("bash", &args, &[]);
    assert!(prompt.contains(&marker));
    assert!(!prompt.contains(&long));
}

#[test]
fn short_args_are_not_truncated() {
    let rendered = render_args(&json!({"command": "ls"}));
    assert_eq!(rendered, r#"{"command":"ls"}"#);
}

#[test]
fn truncation_counts_chars_not_bytes() {
    let long = "あ".repeat(MAX_ARGS_CHARS + 10);
    let rendered = render_args(&Value::String(long));
    assert!(rendered.contains("…(truncated, 12 chars omitted)"), "{}", &rendered[rendered.len() - 60..]);
}

#[test]
fn secret_values_are_masked_in_prompt() {
    let args = json!({
        "api_key": "sk-TESTONLY-1234",
        "nested": {"Authorization": "Bearer abc.def", "password": "hunter2"},
        "headers": [{"X-Auth-Token": "tok-999"}],
        "client_secret": "cs-777",
        "url": "https://example.com"
    });
    let p = build_classifier_prompt("web_fetch", &args, &[]);
    for raw in ["sk-TESTONLY-1234", "Bearer abc.def", "hunter2", "tok-999", "cs-777"] {
        assert!(!p.contains(raw), "secret {raw} leaked: {p}");
    }
    assert!(p.contains(r#""api_key":"***""#), "{p}");
    assert!(p.contains("https://example.com"), "non-secret value must stay: {p}");
}

#[test]
fn non_secret_keys_are_kept() {
    let args = json!({"max_tokens": 100, "command": "echo hi", "token": null});
    let masked = redact_secrets(&args);
    assert_eq!(masked["max_tokens"], json!(100));
    assert_eq!(masked["command"], json!("echo hi"));
    assert_eq!(masked["token"], Value::Null);
}
#[test]
fn prompt_includes_auto_mode_rules() {
    let p = build_classifier_prompt(
        "bash",
        &json!({"command": "ls"}),
        &["Never push to main".to_string(), "Read files".to_string()],
    );
    assert!(p.contains("Auto mode rules"), "{p}");
    assert!(p.contains("Never push to main"), "{p}");
    assert!(p.contains("Read files"), "{p}");
}

#[test]
fn prompt_without_auto_mode_rules_omits_rules_section() {
    let p = build_classifier_prompt("bash", &json!({"command": "ls"}), &[]);
    assert!(!p.contains("Auto mode rules"), "{p}");
}
