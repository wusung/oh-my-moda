use super::*;

fn text(s: &str) -> Value {
    json!({"content": [{"type": "text", "text": s}]})
}

#[test]
fn prompt_tool_allow_with_updated_input() {
    let r = text(r#"{"behavior":"allow","updatedInput":{"command":"true"}}"#);
    match parse_prompt_tool_result("mcp__perm__approve", &r) {
        PromptAnswer::Allow(Some(v)) => assert_eq!(v, json!({"command": "true"})),
        _ => panic!("expected allow with updatedInput"),
    }
}

#[test]
fn prompt_tool_deny_message_verbatim() {
    let r = text(r#"{"behavior":"deny","message":"PERM-TOOL-DENY"}"#);
    match parse_prompt_tool_result("mcp__perm__approve", &r) {
        PromptAnswer::Deny(m) => assert_eq!(m, "PERM-TOOL-DENY"),
        _ => panic!("expected deny"),
    }
}

#[test]
fn prompt_tool_invalid_response_denies() {
    assert!(matches!(parse_prompt_tool_result("mcp__p__a", &text("nope")), PromptAnswer::Deny(_)));
}

#[test]
fn headless_host_without_tool_is_not_interactive() {
    let mut s = Settings::default();
    s.permissions.headless = true;
    assert!(!decide_interactive(&s, true));
    s.permissions.prompt_tool = Some("mcp__perm__approve".into());
    assert!(decide_interactive(&s, false));
    s.permissions.prompts = PermissionPrompts::Deny;
    assert!(!decide_interactive(&s, true));
    s.permissions.headless = false;
    assert!(decide_interactive(&s, true));
}

#[test]
fn host_unanswered_mentions_needs_approval() {
    assert!(host_unanswered_message("Bash(touch x)").contains("needs approval"));
}
