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

/// REQ-401：參數規則在自動放行（`acceptEdits`、`bypassPermissions`）之前套用；拿掉規則即放行。
/// 沒有回答者，所以 ask 也不放行。
#[cfg(unix)]
#[tokio::test]
async fn param_rules_come_before_mode_auto_allow() {
    use crate::loop_::tool_permission::tests::gate_with;
    use crate::loop_::ToolPermission;

    let args = json!({ "command": "mkdir sa415-new", "run_in_background": true });
    for mode in [PermissionMode::AcceptEdits, PermissionMode::BypassPermissions] {
        let gate = |deny: &[&str], ask: &[&str]| {
            let list = |rules: &[&str]| rules.iter().map(|r| r.to_string()).collect::<Vec<_>>();
            let mut settings = Settings::default();
            settings.permissions.mode = mode;
            settings.permissions.deny = list(deny);
            settings.permissions.ask = list(ask);
            gate_with(settings, args.clone())
        };
        let rule = "Bash(run_in_background:true)";
        let control = gate(&[], &[]).await;
        assert!(matches!(control, ToolPermission::Allow), "{mode:?} 對照：{control:?}");
        let denied = gate(&[rule], &[]).await;
        assert!(matches!(denied, ToolPermission::Deny(_)), "{mode:?} deny：{denied:?}");
        let asked = gate(&[], &[rule]).await;
        assert!(!matches!(asked, ToolPermission::Allow), "{mode:?} ask：{asked:?}");
    }
}
