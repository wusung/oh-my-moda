use super::*;
use serde_json::json;

fn v(rules: &[&str]) -> Vec<String> {
    rules.iter().map(|s| s.to_string()).collect()
}

fn allow(rules: &[&str], server: &str, tool: &str, args: Value) -> bool {
    matches!(evaluate(&v(rules), &[], &[], server, tool, &args), RuleDecision::Allow(_))
}

fn deny(rules: &[&str], server: &str, tool: &str, args: Value) -> bool {
    matches!(evaluate(&[], &[], &v(rules), server, tool, &args), RuleDecision::Deny(_))
}

#[test]
fn server_and_tool_level_rules_match() {
    for r in ["mcp__t", "mcp__t__*", "mcp__t__echo", "mcp__t__ec*"] {
        assert!(allow(&[r], "t", "echo", json!({})), "allow {r}");
        assert!(deny(&[r], "t", "echo", json!({})), "deny {r}");
    }
    assert!(!allow(&["mcp__t__echo"], "t", "slow", json!({})));
    assert!(!deny(&["mcp__u"], "t", "echo", json!({})));
}

#[test]
fn unanchored_allow_globs_are_skipped_but_deny_globs_apply() {
    assert!(!allow(&["mcp__*"], "t", "echo", json!({})));
    assert!(!allow(&["mcp__*__echo"], "t", "echo", json!({})));
    assert!(deny(&["mcp__*"], "t", "echo", json!({})));
    assert!(deny(&["mcp__t*"], "t", "echo", json!({})));
}

#[test]
fn allow_with_specifier_never_matches() {
    assert!(!allow(&["mcp__t__echo(text:hi)"], "t", "echo", json!({"text": "hi"})));
}

#[test]
fn parameter_level_deny_uses_param_pattern() {
    let r = ["mcp__t__echo(text:secret*)"];
    assert!(deny(&r, "t", "echo", json!({"text": "secret1"})));
    assert!(!deny(&r, "t", "echo", json!({"text": "ok"})));
}

#[test]
fn server_names_with_double_underscore_follow_cc() {
    // allow：只有完整萬用字元形式放行 `reports__v2` 的工具。
    assert!(allow(&["mcp__reports__v2__*"], "reports__v2", "q", json!({})));
    assert!(!allow(&["mcp__reports__v2"], "reports__v2", "q", json!({})));
    assert!(!allow(&["mcp__reports"], "reports__v2", "q", json!({})));
    // deny／ask：兩個較短的名稱也涵蓋該 server 全部工具。
    assert!(deny(&["mcp__reports__v2"], "reports__v2", "q", json!({})));
    assert!(deny(&["mcp__reports"], "reports__v2", "q", json!({})));
}

#[test]
fn deny_beats_allow() {
    let d = evaluate(&v(&["mcp__t__*"]), &[], &v(&["mcp__t__echo"]), "t", "echo", &json!({}));
    assert_eq!(d, RuleDecision::Deny("mcp__t__echo".into()));
}

#[test]
fn hidden_by_deny_ignores_specifier_rules() {
    assert!(hidden_by_deny(&v(&["mcp__t__slow"]), "t", "slow").is_some());
    assert!(hidden_by_deny(&v(&["mcp__t__slow"]), "t", "echo").is_none());
    assert!(hidden_by_deny(&v(&["mcp__t"]), "t", "echo").is_some());
    assert!(hidden_by_deny(&v(&["mcp__*"]), "t", "echo").is_some());
    assert!(hidden_by_deny(&v(&["mcp__t__echo(text:x*)"]), "t", "echo").is_none());
}

#[test]
fn check_rule_accepts_server_level_and_global_mcp_names() {
    assert!(check_rule("mcp__t").is_ok());
    assert!(check_rule("mcp__*").is_ok());
    assert!(check_rule("ListMcpResourcesTool").is_ok());
    assert!(check_rule("mcp__").is_err());
}
