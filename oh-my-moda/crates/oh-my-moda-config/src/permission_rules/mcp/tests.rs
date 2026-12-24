use super::*;
use serde_json::json;

fn denies(rule: &str, server: &str, tool: &str) -> bool {
    mcp_rule_matches(rule, server, tool, &json!({"text": "secret1"}))
}

fn allows(rule: &str, server: &str, tool: &str) -> bool {
    evaluate_mcp_rules(&[rule.to_string()], &[], &[], server, tool, &json!({"text": "hi"})) != RuleDecision::Unmatched
}

#[test]
fn deny_covers_servers_globs_and_original_names() {
    for rule in [
        "mcp", "mcp__*", "mcp__my_srv", "mcp__my_srv__*", "mcp__my_srv__get_*", "mcp__*__get_data",
        "mcp__my_srv__get_data", "mcp__my.srv", "mcp__my.srv__*", "mcp__my.srv__get data",
        "mcp__my.srv__get data(text:secret*)", "*", "*__get_data", "Mcp__My_Srv__*",
    ] {
        assert!(denies(rule, "my.srv", "get data"), "{rule}");
        assert!(check_rule(rule).is_ok(), "{rule}: {:?}", check_rule(rule));
    }
    for rule in ["mcp__my", "mcp__other__*", "mcp__my_srv__get", "mcp__my_srv__get_data(text:x*)", "Bash", "get*"] {
        assert!(!denies(rule, "my.srv", "get data"), "{rule}");
    }
}

#[test]
fn deny_covers_tool_names_with_parentheses() {
    assert!(denies("mcp__s__get(data)", "s", "get(data)"));
    assert!(denies("mcp__s__a)b", "s", "a)b"));
}

#[test]
fn server_names_with_double_underscore() {
    // Claude Code: as deny rules both names cover the server; as allow rules neither does.
    for rule in ["mcp__reports", "mcp__reports__v2", "mcp__reports__v2__*"] {
        assert!(denies(rule, "reports__v2", "run"), "{rule}");
    }
    for rule in ["mcp__reports", "mcp__reports__v2", "mcp__reports__*"] {
        assert!(!allows(rule, "reports__v2", "run"), "{rule}");
    }
    assert!(allows("mcp__reports__v2__*", "reports__v2", "run"));
    assert!(!allows("mcp__end_", "end_", "run"));
    assert!(allows("mcp__end___*", "end_", "run"));
}

#[test]
fn allow_must_be_anchored_and_without_specifier() {
    for rule in ["mcp__t", "mcp__t__*", "mcp__t__ec*", "mcp__t__echo"] {
        assert!(allows(rule, "t", "echo"), "{rule}");
        assert_eq!(mcp_allow_rule_problem(rule), None, "{rule}");
    }
    for rule in ["mcp", "mcp__*", "mcp__t*", "mcp__*__echo", "mcp__t__echo(text:hi)", "mcp__t__echo(*)", "mcp__t.x__echo"] {
        assert!(!allows(rule, "t", "echo"), "{rule}");
        assert!(mcp_allow_rule_problem(rule).is_some(), "{rule}");
    }
    assert!(!allows("*", "t", "echo"));
    assert_eq!(mcp_allow_rule_problem("Bash(git *)"), None);
}

#[test]
fn bare_deny_removes_tools_but_parameter_deny_does_not() {
    assert!(mcp_fully_denied("mcp__t", "mcp__t__echo"));
    assert!(mcp_fully_denied("mcp", "ReadMcpResourceTool"));
    assert!(mcp_fully_denied("mcp__*", "ReadMcpResourceTool"));
    assert!(mcp_fully_denied("mcp__*", "ListMcpResourcesTool"));
    assert!(!mcp_fully_denied("mcp__t__*", "ReadMcpResourceTool"));
    assert!(!mcp_fully_denied("mcp__t__echo(text:x)", "mcp__t__echo"));
    assert!(!mcp_fully_denied("mcp", "bash"));
}
