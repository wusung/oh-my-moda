use super::*;
use serde_json::json;

fn run(body: &str) -> Result<String, String> {
    interpret(body.as_bytes(), &Secrets::default())
}

#[test]
fn empty_and_object_bodies_succeed() {
    for body in ["", " \r\n\t"] {
        assert_eq!(run(body), Ok(String::new()));
    }
    for body in [
        "{}", r#"{"unknown":1}"#, r#"{"decision":"approve"}"#, r#"{"decision":null,"hookSpecificOutput":null}"#,
        r#"{"hookSpecificOutput":{"permissionDecision":"allow"}}"#,
    ] {
        assert!(run(body).is_ok(), "{body}");
    }
}

/// 不從文字中擷取 JSON，也不接受物件以外的 JSON。
#[test]
fn anything_else_is_not_json() {
    let deny = r#"{"hookSpecificOutput":{"permissionDecision":"deny"}}"#;
    for body in ["plain", "[1]", "null", "\"x\"", "1", &format!("log\n{deny}"), &format!("{deny} trailing"), &format!("{deny}{deny}")] {
        assert_eq!(run(body), Err(format!("HTTP hook must return JSON, but got non-JSON response body: {body}")));
    }
    assert!(interpret(b"\xff\xfe", &Secrets::default()).is_err());
}

#[test]
fn schema_violations_fail_but_a_valid_deny_wins() {
    for (body, field) in [
        (r#"{"hookSpecificOutput":[]}"#, "hookSpecificOutput"),
        (r#"{"hookSpecificOutput":{"permissionDecision":"maybe"}}"#, "permissionDecision"),
        (r#"{"hookSpecificOutput":{"permissionDecision":1}}"#, "permissionDecision"),
        (r#"{"decision":"deny"}"#, "decision"),
        (r#"{"decision":true}"#, "decision"),
    ] {
        let error = run(body).unwrap_err();
        assert!(error.starts_with("Hook JSON output validation failed — ") && error.contains(field), "{error}");
    }
    let mixed = r#"{"decision":1,"hookSpecificOutput":{"permissionDecision":"deny","permissionDecisionReason":"no"}}"#;
    assert_eq!(parse_pre_tool_use_deny(&run(mixed).unwrap()).as_deref(), Some("no"));
}

/// 理由與引用的內容都要過濾控制字元、遮蔽機密並截斷。
#[test]
fn server_text_is_cleaned() {
    let mut secrets = Secrets::default();
    secrets.add("MARK-secret");
    let evil = "\u{1b}]0;x\u{7}a MARK-\u{1b}secret \u{202e}b";
    let body = json!({"reason": evil, "hookSpecificOutput": {"permissionDecision": "deny", "permissionDecisionReason": evil}});
    let output = interpret(body.to_string().as_bytes(), &secrets).unwrap();
    assert_eq!(parse_pre_tool_use_deny(&output).as_deref(), Some("]0;xa [redacted] b"));
    let error = interpret(evil.as_bytes(), &secrets).unwrap_err();
    assert!(error.ends_with("body: ]0;xa [redacted] b"), "{error:?}");
    let error = interpret(format!("{}MARK-secret", "長".repeat(495)).as_bytes(), &secrets).unwrap_err();
    assert!(error.ends_with("長[reda… (truncated)"), "{error}");
}

/// `additionalContext` 只過濾，不截斷：過長時由接收端存檔（D-202）。
#[test]
fn additional_context_is_cleaned_but_not_truncated() {
    let long = "x".repeat(REASON_CHARS + 1);
    let output = run(&json!({"hookSpecificOutput": {"additionalContext": format!("\u{1b}{long}")}}).to_string()).unwrap();
    let output: Value = serde_json::from_str(&output).unwrap();
    assert_eq!(output["hookSpecificOutput"]["additionalContext"], json!(long));
}
