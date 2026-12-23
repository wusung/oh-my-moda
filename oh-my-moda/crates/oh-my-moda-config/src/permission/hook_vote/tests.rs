use super::super::{decide, decide_with_hook, Decision, ToolClass};
use super::*;
use crate::permission_rules::RuleDecision;
use crate::settings::PermissionPrompts;
use PermissionMode::*;

const MODES: [PermissionMode; 7] = [Manual, Accept, AcceptEdits, Plan, Auto, DontAsk, BypassPermissions];

fn run(mode: PermissionMode, class: ToolClass, rule: &RuleDecision, hook: HookVote, fail_closed: bool, interactive: bool) -> Decision {
    decide_with_hook(mode, PermissionPrompts::User, interactive, class, rule, hook, fail_closed, None, "x")
}

fn guarded(hit: Hit) -> ToolClass {
    ToolClass::Guarded { hit, unresolvable: false }
}

/// AC-004-08：受保護與關鍵路徑的結果與沒有 hook 決策時相同。
#[test]
fn allow_never_changes_guarded_paths() {
    for mode in MODES {
        for hit in [Hit::ProtectedWrite("/p".into()), Hit::CriticalRemoval("/".into())] {
            let class = guarded(hit);
            let none = run(mode, class.clone(), &RuleDecision::Unmatched, HookVote::None, false, true);
            assert_eq!(run(mode, class, &RuleDecision::Unmatched, HookVote::Allow, false, true), none, "{mode:?}");
        }
    }
}

#[test]
fn allow_approves_other_calls_outside_plan_mode() {
    for mode in MODES {
        let got = run(mode, ToolClass::Other, &RuleDecision::Unmatched, HookVote::Allow, false, false);
        assert_eq!(got == Decision::HookAllow, mode != Plan, "{mode:?}");
        let read = run(mode, ToolClass::ReadOnly, &RuleDecision::Unmatched, HookVote::Allow, false, false);
        assert_eq!(read, Decision::HookAllow, "{mode:?}");
        let unknown = guarded(Hit::UnknownRemoval("$X".into()));
        let got = run(mode, unknown, &RuleDecision::Unmatched, HookVote::Allow, false, false);
        assert_eq!(got == Decision::HookAllow, !matches!(mode, Plan | Auto), "{mode:?}");
    }
}

#[test]
fn ask_wins_over_everything_but_rules() {
    let (deny, ask) = (RuleDecision::Deny("r".into()), RuleDecision::Ask("r".into()));
    for mode in MODES {
        for class in [ToolClass::ReadOnly, ToolClass::Other, guarded(Hit::ProtectedWrite("/p".into()))] {
            for rule in [RuleDecision::Unmatched, RuleDecision::Allow("r".into())] {
                assert_eq!(run(mode, class.clone(), &rule, HookVote::Ask, false, false), Decision::HookAsk, "{mode:?}");
            }
        }
        for rule in [&deny, &ask] {
            for hook in [HookVote::Allow, HookVote::Ask] {
                let none = run(mode, ToolClass::Other, rule, HookVote::None, false, true);
                assert_eq!(run(mode, ToolClass::Other, rule, hook, false, true), none, "{mode:?} {rule:?}");
            }
        }
    }
}

#[test]
fn broken_settings_come_before_hook_decisions() {
    for mode in MODES {
        for hook in [HookVote::Allow, HookVote::Ask] {
            let got = run(mode, ToolClass::ReadOnly, &RuleDecision::Unmatched, hook, true, false);
            assert!(matches!(got, Decision::Deny { .. }), "{mode:?} {hook:?}");
        }
        let got = run(mode, ToolClass::ReadOnly, &RuleDecision::Unmatched, HookVote::Allow, true, true);
        assert!(matches!(got, Decision::Prompt { .. }), "{mode:?}");
        let got = run(mode, ToolClass::ReadOnly, &RuleDecision::Unmatched, HookVote::Ask, true, true);
        assert_eq!(got, Decision::HookAsk, "{mode:?}：詢問時保留 hook 的理由");
    }
}

#[test]
fn decide_is_the_same_without_a_hook() {
    for mode in MODES {
        let direct = decide(mode, PermissionPrompts::User, true, ToolClass::Other, &RuleDecision::Unmatched, false, None, "x");
        assert_eq!(direct, run(mode, ToolClass::Other, &RuleDecision::Unmatched, HookVote::None, false, true));
    }
}
