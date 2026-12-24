//! D-172：唯讀的 Bash 命令在規則、hook、模式與設定檔損毀時的優先序（FR-304-15）。

use oh_my_moda_config::permission::{decide_with_hook, Decision, HookVote, ToolClass};
use oh_my_moda_config::permission_rules::RuleDecision;
use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use PermissionMode::*;

const MODES: [PermissionMode; 7] = [Manual, Accept, AcceptEdits, Plan, Auto, DontAsk, BypassPermissions];

fn decide(mode: PermissionMode, rule: &RuleDecision, hook: HookVote, interactive: bool, fail_closed: bool) -> Decision {
    decide_with_hook(mode, PermissionPrompts::User, interactive, ToolClass::ReadOnlyCommand, rule, hook, fail_closed, None, "x")
}

#[test]
fn every_mode_runs_without_asking() {
    for mode in MODES {
        for interactive in [true, false] {
            for hook in [HookVote::None, HookVote::Allow] {
                let got = decide(mode, &RuleDecision::Unmatched, hook, interactive, false);
                assert_eq!(got, Decision::ReadOnlyAllow, "{mode:?} {hook:?}");
            }
        }
    }
}

#[test]
fn rules_and_hooks_come_first() {
    let (deny, ask) = (RuleDecision::Deny("r".into()), RuleDecision::Ask("r".into()));
    for mode in MODES {
        assert!(matches!(decide(mode, &deny, HookVote::Allow, true, false), Decision::Deny { .. }), "{mode:?}");
        assert!(matches!(decide(mode, &ask, HookVote::Allow, false, false), Decision::Deny { .. }), "{mode:?}");
        assert_eq!(decide(mode, &RuleDecision::Unmatched, HookVote::Ask, true, false), Decision::HookAsk, "{mode:?}");
    }
    assert!(matches!(decide(Manual, &ask, HookVote::None, true, false), Decision::Prompt { .. }));
}

/// 設定檔讀不懂時，可能有沒讀到的 deny 規則。
#[test]
fn broken_settings_still_ask() {
    for mode in MODES {
        assert!(matches!(decide(mode, &RuleDecision::Unmatched, HookVote::None, true, true), Decision::Prompt { .. }), "{mode:?}");
        assert!(matches!(decide(mode, &RuleDecision::Unmatched, HookVote::None, false, true), Decision::Deny { .. }), "{mode:?}");
    }
}
