use super::*;

fn eval(allow: &[&str], ask: &[&str], deny: &[&str], invoked: &str, args: &str) -> RuleDecision {
    let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    let permissions = PermissionsSettings { allow: own(allow), ask: own(ask), deny: own(deny), ..Default::default() };
    let other = ["plug:alias".to_string(), "deploy".to_string()];
    evaluate(&permissions, &SkillRuleTarget { name: "plug:deploy", invoked, other_names: &other, args })
}

#[test]
fn deny_matches_every_name_and_ignores_arguments() {
    for rule in ["Skill", "skill", "Skill(*)", "Skill(plug:deploy)", "Skill(deploy)", "Skill(plug:alias)", "Skill(/deploy)", "Skill(plug:*)", "Skill(deploy *)"] {
        for args in ["", "prod now"] {
            assert_eq!(eval(&[], &[], &[rule], "plug:deploy", args), RuleDecision::Deny(rule.to_string()), "{rule}");
        }
    }
    for rule in ["Skill(dep)", "Skill(deploy2)", "Skill(other:*)", "Bash(deploy)", "Bash"] {
        assert_eq!(eval(&[], &[], &[rule], "plug:deploy", ""), RuleDecision::Unmatched, "{rule}");
    }
}

#[test]
fn allow_matches_own_and_invoked_name_only() {
    let allow = |rule: &str, invoked: &str| matches!(eval(&[rule], &[], &[], invoked, "x"), RuleDecision::Allow(_));
    assert!(allow("Skill(plug:deploy)", "deploy"));
    assert!(allow("Skill(deploy)", "deploy"));
    assert!(!allow("Skill(deploy)", "plug:deploy"));
    assert!(allow("Skill(plug:deploy *)", "plug:deploy"));
}

#[test]
fn argument_patterns_and_precedence() {
    assert!(matches!(eval(&["Skill(deploy staging)"], &[], &[], "deploy", "staging"), RuleDecision::Allow(_)));
    assert_eq!(eval(&["Skill(deploy staging)"], &[], &[], "deploy", "prod"), RuleDecision::Unmatched);
    assert!(matches!(eval(&["Skill"], &["Skill(deploy)"], &[], "deploy", ""), RuleDecision::Ask(_)));
    assert!(matches!(eval(&["Skill"], &["Skill"], &["Skill(deploy)"], "deploy", ""), RuleDecision::Deny(_)));
}
