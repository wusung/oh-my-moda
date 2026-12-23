//! SA-323：Bash 規則與檔案規則的合併順序，以及 ask 在互動時詢問。只判定，不執行命令。

use super::*;
use oh_my_moda_config::permission::{decide, Decision, ToolClass};
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use serde_json::json;

fn judge(allow: &[&str], ask: &[&str], deny: &[&str], command: &str) -> RuleDecision {
    let list = |rules: &[&str]| rules.iter().map(|r| r.to_string()).collect::<Vec<_>>();
    let mut settings = Settings::default();
    settings.permissions.allow = list(allow);
    settings.permissions.ask = list(ask);
    settings.permissions.deny = list(deny);
    evaluate("bash", &json!({ "command": command }), &settings, None, PermissionMode::Manual, Some(command), None)
}

#[test]
fn file_rules_only_tighten_bash_rules() {
    let secret = "cat sa323-secret.txt";
    let (read, bash) = ("Read(sa323-secret.txt)", "Bash(cat *)");
    let deny = |r: &str| RuleDecision::Deny(r.to_string());
    let ask = |r: &str| RuleDecision::Ask(r.to_string());
    let allow = |r: &str| RuleDecision::Allow(r.to_string());
    assert_eq!(judge(&[bash], &[], &[], secret), allow(bash));
    assert_eq!(judge(&[bash], &[], &[read], secret), deny(read));
    assert_eq!(judge(&[bash], &[read], &[], secret), ask(read));
    assert_eq!(judge(&[], &[bash], &[read], secret), deny(read));
    assert_eq!(judge(&[], &[bash, read], &[], secret), ask(bash));
    assert_eq!(judge(&[], &[read], &[bash], secret), deny(bash));
    assert_eq!(judge(&[read], &[], &[], secret), RuleDecision::Unmatched);
}

#[test]
fn ask_prompts_when_interactive() {
    let rule = judge(&["Bash"], &["Read(sa323-secret.txt)"], &[], "true; cat sa323-secret.txt");
    for mode in [PermissionMode::Manual, PermissionMode::BypassPermissions] {
        let decision = decide(mode, PermissionPrompts::User, true, ToolClass::Other, &rule, false, None, "Bash");
        assert!(matches!(&decision, Decision::Prompt { reason } if reason.contains("Read(sa323-secret.txt)")), "{decision:?}");
    }
}
