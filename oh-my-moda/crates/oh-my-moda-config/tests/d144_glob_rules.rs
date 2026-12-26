//! D-144：工具名稱含 `*` 的規則。deny、ask 生效；allow 只接受 `mcp__<server>__` 之後的 `*`。

use oh_my_moda_config::path_rules::{self, AccessKind, FileAccess, Roots};
use oh_my_moda_config::permission_rules::bash::{judge, Place};
use oh_my_moda_config::permission_rules::{check_rule_in, evaluate_rules, RuleDecision, RuleList};
use oh_my_moda_config::settings::PermissionsSettings;
use oh_my_moda_config::skill_rules::{evaluate, SkillRuleTarget};
use std::path::Path;

fn list(rule: &str) -> Vec<String> {
    vec![rule.to_string()]
}

#[test]
fn only_allow_rejects_open_globs() {
    for rule in ["*", "B*", "*ash", "*__echo", "Mcp__t__*"] {
        assert_eq!(check_rule_in(rule, RuleList::Deny), Ok(()), "{rule}");
        assert_eq!(check_rule_in(rule, RuleList::Ask), Ok(()), "{rule}");
        assert!(check_rule_in(rule, RuleList::Allow).unwrap_err().contains("mcp__<server>__"), "{rule}");
    }
    for rule in ["mcp__t__*", "mcp__t__ec*", "Bash(git *)", "Bash(*)"] {
        assert_eq!(check_rule_in(rule, RuleList::Allow), Ok(()), "{rule}");
    }
    for rule in ["B*(git *)", "*(*)", "*(x)", "rm *", "-*"] {
        for list in [RuleList::Allow, RuleList::Ask, RuleList::Deny] {
            assert!(check_rule_in(rule, list).is_err(), "{rule}");
        }
    }
}

/// 沒有先過濾設定時，allow 的 `*` 也不放行任何工具。
#[test]
fn every_evaluator_follows_the_list() {
    let roots = Roots { start: "/w".into(), ..Roots::current(Path::new("/w"), None) };
    let path = Path::new("/w/a.txt");
    let access = FileAccess { kind: AccessKind::Write, raw: "/w/a.txt", path };
    let skill = SkillRuleTarget { name: "s", invoked: "s", other_names: &[], args: "" };
    let decide = |p: &PermissionsSettings| {
        [
            evaluate_rules(&p.allow, &p.ask, &p.deny, "WebFetch", None),
            evaluate_rules(&p.allow, &p.ask, &p.deny, "Bash", Some("ls")),
            path_rules::evaluate(p, "Edit", &access, &roots),
            evaluate(p, &skill),
        ]
    };
    let rules = |allow, ask, deny| PermissionsSettings { allow, ask, deny, ..Default::default() };
    let star = || "*".to_string();
    assert!(decide(&rules(list("*"), vec![], vec![])).iter().all(|d| *d == RuleDecision::Unmatched));
    assert!(decide(&rules(vec![], list("*"), vec![])).iter().all(|d| *d == RuleDecision::Ask(star())));
    assert!(decide(&rules(vec![], list("*"), list("*"))).iter().all(|d| *d == RuleDecision::Deny(star())));
}

/// Bash 重新導向的寫入另依 Edit 判定：涵蓋 Edit 的 `*` 不能當成只管 Read 而略過。
#[test]
fn redirected_writes_obey_globs_that_cover_edit() {
    let roots = Roots { start: "/w".into(), ..Roots::current(Path::new("/w"), None) };
    let allow = ["Bash(echo *)".to_string(), "Edit".to_string()];
    let run = |ask: &str| {
        let permissions = PermissionsSettings { allow: allow.to_vec(), ask: list(ask), ..Default::default() };
        let place = Place { permissions: &permissions, cwd: Path::new("/w"), roots: &roots, accept_edits: false };
        judge(oh_my_moda_config::bash_script::ShellKind::Sh, &allow, &[], &[], "echo a > /w/x", Some(&place)).decision
    };
    assert!(matches!(run("Rea*"), RuleDecision::Allow(_)));
    assert_eq!(run("*"), RuleDecision::Unmatched);
    assert_eq!(run("*d*"), RuleDecision::Unmatched);
}
