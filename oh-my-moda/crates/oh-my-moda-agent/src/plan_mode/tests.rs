//! `PlanModeState` 的覆寫（SA-381、REQ-332 FR-332-12）。

use super::*;
use PermissionMode::{Accept, AcceptEdits, Auto, BypassPermissions, DontAsk, Manual, Plan};

#[test]
fn override_applies_only_over_manual_and_dont_ask() {
    for own in [Manual, DontAsk, Plan, AcceptEdits, Auto] {
        for main in [Manual, DontAsk] {
            assert_eq!(PlanModeState::new(main).with_override(own).get(), own, "{main:?} + {own:?}");
        }
        for main in [Plan, Accept, AcceptEdits, Auto, BypassPermissions] {
            assert_eq!(PlanModeState::new(main).with_override(own).get(), main, "{main:?} + {own:?}");
        }
    }
}

#[test]
fn nested_agent_starts_from_the_effective_mode_of_its_parent() {
    let main = PlanModeState::new(Manual);
    // 上一層已是 acceptEdits：再下一層的值不套用。
    assert_eq!(main.with_override(AcceptEdits).with_override(DontAsk).get(), AcceptEdits);
    // 上一層是 dontAsk：再下一層的值套用。
    assert_eq!(main.with_override(DontAsk).with_override(Plan).get(), Plan);
}

#[test]
fn running_child_follows_a_later_change_of_the_main_session() {
    let main = PlanModeState::new(Manual);
    let child = main.with_override(AcceptEdits);
    assert_eq!((main.get(), child.get()), (Manual, AcceptEdits));
    main.set(Plan);
    assert_eq!(child.get(), Plan);
    main.set(DontAsk);
    assert_eq!(child.get(), AcceptEdits);
}
