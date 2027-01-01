use super::*;
use crate::permission_rules::{check_rule_in, evaluate_rules, mcp_rule_matches, RuleList};
use crate::settings::PermissionsSettings;
use crate::skill_rules::{evaluate_input, SkillRuleTarget};
use serde_json::json;

fn hits(rule: &str, tool: &str, input: Value) -> bool {
    let rules = [rule.to_string()];
    let base = RuleDecision::Unmatched;
    let denied = restrict(base.clone(), &rules, &[], tool, &input) == RuleDecision::Deny(rule.to_string());
    let asked = restrict(base, &[], &rules, tool, &input) == RuleDecision::Ask(rule.to_string());
    assert_eq!(denied, asked, "deny 與 ask 的比對必須一致：{rule} {input}");
    denied
}

/// 依清單分別放進 deny、ask，回傳主參數比對是否命中（舊語法）。
fn legacy_hits(rule: &str, tool: &str, arg: &str) -> bool {
    let rules = [rule.to_string()];
    let denied = evaluate_rules(&[], &[], &rules, tool, Some(arg)) == RuleDecision::Deny(rule.to_string());
    let asked = evaluate_rules(&[], &rules, &[], tool, Some(arg)) == RuleDecision::Ask(rule.to_string());
    assert_eq!(denied, asked, "{rule} {arg}");
    denied
}

fn valid_in_deny_and_ask(rule: &str) -> bool {
    let deny = check_rule_in(rule, RuleList::Deny);
    assert_eq!(deny.is_ok(), check_rule_in(rule, RuleList::Ask).is_ok(), "{rule}: {deny:?}");
    deny.is_ok()
}

#[test]
fn field_value_must_match_whole_value_or_glob() {
    for rule in ["Agent(model:opus)", "Agent( model : op* )", "Task(model:opus)", "Agent(model:*)"] {
        assert!(valid_in_deny_and_ask(rule), "{rule}");
        assert!(hits(rule, "Agent", json!({"model": "opus"})), "{rule}");
        assert!(!hits(rule, "Agent", json!({"prompt": "x"})), "{rule}");
        assert!(!hits(rule, "Agent", json!({"model": null})), "{rule}");
    }
    assert!(!hits("Agent(model:opus)", "Agent", json!({"model": "sonnet"})));
    assert!(!hits("Agent(model:opu)", "Agent", json!({"model": "opus"})));
    assert!(!hits("Agent(model:opus)", "create_subagent", json!({"model": "opus"})));
}

#[test]
fn booleans_and_numbers_compare_as_text() {
    assert!(hits("Bash(run_in_background:true)", "bash", json!({"run_in_background": true})));
    assert!(!hits("Bash(run_in_background:true)", "bash", json!({"run_in_background": false})));
    assert!(hits("Bash(timeout:5000)", "bash", json!({"timeout": 5000})));
}

#[test]
fn non_scalar_values_count_as_a_hit() {
    for value in [json!([]), json!(["a"]), json!({"a": 1})] {
        assert!(hits("Agent(model:opus)", "Agent", json!({"model": value})), "{value}");
    }
}

#[test]
fn restrict_only_tightens() {
    let rules = ["Bash(run_in_background:true)".to_string()];
    let input = json!({"run_in_background": true});
    let allow = RuleDecision::Allow("Bash".to_string());
    let ask = RuleDecision::Ask("Bash(ls *)".to_string());
    let deny = RuleDecision::Deny("Bash(rm *)".to_string());
    assert_eq!(restrict(allow.clone(), &[], &rules, "bash", &input), RuleDecision::Ask(rules[0].clone()));
    assert_eq!(restrict(ask.clone(), &[], &rules, "bash", &input), ask);
    assert_eq!(restrict(deny.clone(), &[], &rules, "bash", &input), deny);
    assert_eq!(restrict(ask, &rules, &[], "bash", &input), RuleDecision::Deny(rules[0].clone()));
    assert_eq!(restrict(allow.clone(), &[], &[], "bash", &input), allow);
}

#[test]
fn primary_fields_are_rejected_with_a_suggestion() {
    for (rule, better) in [
        ("Bash(command:touch *)", "Bash(touch *)"),
        ("Read(file_path:./a)", "Read(./a)"),
        ("Edit(path:./a)", "Edit(./a)"),
        ("Write(file_path:./a)", "Edit(./a)"),
        ("NotebookEdit(notebook_path:a.ipynb)", "Edit(a.ipynb)"),
        ("Grep(path:src)", "Read(src)"),
        ("Glob(path:src)", "Read(src)"),
        ("WebFetch(url:https://x.com/a)", "WebFetch(domain:x.com)"),
    ] {
        assert!(!valid_in_deny_and_ask(rule), "{rule}");
        let reason = check_rule_in(rule, RuleList::Deny).unwrap_err();
        assert!(reason.contains(better), "{rule}: {reason}");
    }
    assert!(!legacy_hits("Bash(command:touch *)", "bash", "touch x"));
    assert!(legacy_hits("Bash(touch *)", "bash", "touch x"));
}

#[test]
fn allow_rules_do_not_use_parameters() {
    let rules = ["Bash(run_in_background:true)".to_string()];
    assert_eq!(evaluate_rules(&rules, &[], &[], "bash", Some("ls")), RuleDecision::Unmatched);
    assert_eq!(check_rule_in("Bash(command:ls *)", RuleList::Allow), Ok(()));
}

#[test]
fn parameter_rules_are_not_command_patterns() {
    assert!(!legacy_hits("Bash(run_in_background:true)", "bash", "run_in_background:true"));
}

#[test]
fn legacy_bash_prefixes_are_unchanged() {
    assert!(legacy_hits("Bash(git:*)", "bash", "git status"));
    assert!(legacy_hits("Bash(git:*)", "bash", "git"));
    assert!(legacy_hits("Bash(npm run:*)", "bash", "npm run build"));
    assert!(!legacy_hits("Bash(npm run:*)", "bash", "npm install"));
    for (rule, command) in [("Bash(timeout:*)", "timeout 5 ls"), ("Bash(command:*)", "command ls")] {
        assert!(valid_in_deny_and_ask(rule), "{rule}");
        assert!(legacy_hits(rule, "bash", command), "{rule}");
    }
    // 聯集：`timeout:*` 另外命中帶 timeout 欄位的呼叫。
    assert!(hits("Bash(timeout:*)", "bash", json!({"timeout": 1})));
    assert!(!hits("Bash(command:*)", "bash", json!({"command": "ls"})));
}

#[test]
fn legacy_tool_specifiers_are_unchanged() {
    for (rule, tool, arg) in [
        ("WebFetch(domain:*.x.com)", "webfetch", "https://a.x.com/p"),
        ("Read(./secret)", "read", "./secret"),
        ("Edit(./secret)", "edit", "./secret"),
        ("Write(./secret)", "write", "./secret"),
        ("Agent(Explore)", "Agent", "Explore"),
        ("Agent(plugin:name)", "Agent", "plugin:name"),
    ] {
        assert!(valid_in_deny_and_ask(rule), "{rule}");
        assert!(legacy_hits(rule, tool, arg), "{rule}");
    }
    let unresolved = ["WebFetch(domain:x.com)".to_string()];
    assert!(matches!(evaluate_rules(&[], &[], &unresolved, "webfetch", Some("not a url")), RuleDecision::Ask(_)));
    for rule in ["Read(!./keep)", "Edit(!./keep)", "SandboxNetworkAccess(domain:x.com:443)"] {
        assert!(valid_in_deny_and_ask(rule), "{rule}");
    }
}

#[test]
fn legacy_skill_rules_are_unchanged_and_parameters_add_to_them() {
    let decide = |deny: &str, name: &str, input: Value| {
        let permissions = PermissionsSettings { deny: vec![deny.to_string()], ..Default::default() };
        let args = input["args"].as_str().unwrap_or_default();
        let target = SkillRuleTarget { name, invoked: name, other_names: &[], args };
        evaluate_input(&permissions, &target, &input) != RuleDecision::Unmatched
    };
    assert!(decide("Skill(commit)", "commit", json!({"skill": "commit"})));
    assert!(decide("Skill(tools:*)", "tools:commit", json!({"skill": "tools:commit"})));
    assert!(decide("Skill(args:*force*)", "push", json!({"skill": "push", "args": "--force"})));
    assert!(decide("Skill(skill:push)", "push", json!({"skill": "push"})));
    assert!(!decide("Skill(args:*force*)", "push", json!({"skill": "push"})));
}

#[test]
fn legacy_mcp_rules_are_unchanged() {
    let args = json!({"repo": "x"});
    for rule in ["mcp__s", "mcp__s__t", "mcp__s__*", "mcp__*", "mcp__s(*)"] {
        assert!(mcp_rule_matches(rule, "s", "t", &args), "{rule}");
        assert!(valid_in_deny_and_ask(rule), "{rule}");
    }
}

#[test]
fn mcp_server_and_wildcard_parameter_rules_are_skipped() {
    let args = json!({"repo": "x"});
    for rule in ["mcp__s(repo:x)", "mcp__s__*(repo:x)", "mcp__*(repo:x)"] {
        assert!(!mcp_rule_matches(rule, "s", "t", &args), "{rule}");
        assert!(!valid_in_deny_and_ask(rule), "{rule}");
    }
}

#[test]
fn mcp_names_and_values_ignore_case_and_unclear_values_hit() {
    let rule = "mcp__s__t(Repo:acme-private*)";
    assert!(valid_in_deny_and_ask(rule));
    for value in [
        json!("ACME-Private-x"),
        json!(["zz", "acme-private"]),
        json!({"a": 1}),
        json!([{"a": 1}]),
        json!([["a"]]),
        json!(null),
    ] {
        assert!(mcp_rule_matches(rule, "s", "t", &json!({"repo": value})), "{value}");
    }
    for value in [json!("other"), json!(["other"]), json!([])] {
        assert!(!mcp_rule_matches(rule, "s", "t", &json!({"repo": value})), "{value}");
    }
    assert!(!mcp_rule_matches(rule, "s", "t", &json!({})));
    assert!(mcp_rule_matches("mcp__s__t(n:5)", "s", "t", &json!({"n": 5})));
}
