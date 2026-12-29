//! `PlanModeState` 單元測試（SA-381 裁決 3：權限模式覆寫）。

use super::*;
use oh_my_moda_config::settings::PermissionMode;

#[test]
fn get_returns_inner_when_no_overrides() {
    let state = PlanModeState::new(PermissionMode::Manual);
    assert_eq!(state.get(), PermissionMode::Manual);
}

#[test]
fn get_applies_override_when_inner_is_manual() {
    let state = PlanModeState::new(PermissionMode::Manual).with_override(PermissionMode::Auto);
    assert_eq!(state.get(), PermissionMode::Auto);
}

#[test]
fn get_applies_override_when_inner_is_dontask() {
    let state = PlanModeState::new(PermissionMode::DontAsk).with_override(PermissionMode::Plan);
    assert_eq!(state.get(), PermissionMode::Plan);
}

#[test]
fn get_keeps_inner_when_inner_is_plan() {
    // inner 為 Plan（非 Manual/DontAsk），覆寫不生效。
    let state = PlanModeState::new(PermissionMode::Plan).with_override(PermissionMode::Auto);
    assert_eq!(state.get(), PermissionMode::Plan);
}

#[test]
fn get_keeps_inner_when_inner_is_auto() {
    let state = PlanModeState::new(PermissionMode::Auto).with_override(PermissionMode::Manual);
    assert_eq!(state.get(), PermissionMode::Auto);
}

#[test]
fn get_keeps_inner_when_inner_is_acceptedits() {
    let state = PlanModeState::new(PermissionMode::AcceptEdits).with_override(PermissionMode::Auto);
    assert_eq!(state.get(), PermissionMode::AcceptEdits);
}

#[test]
fn get_keeps_inner_when_inner_is_bypasspermissions() {
    let state = PlanModeState::new(PermissionMode::BypassPermissions).with_override(PermissionMode::Manual);
    assert_eq!(state.get(), PermissionMode::BypassPermissions);
}

#[test]
fn nested_overrides_use_previous_effective_mode() {
    // 巢狀兩層：父 Manual → 子 AcceptEdits（因為父 Manual 可被覆寫）；孫 DontAsk（因為子有效模式 AcceptEdits 不可被再覆寫）。
    let parent = PlanModeState::new(PermissionMode::Manual);
    let child = parent.with_override(PermissionMode::AcceptEdits);
    assert_eq!(child.get(), PermissionMode::AcceptEdits);
    let grandchild = child.with_override(PermissionMode::DontAsk);
    // 子有效模式為 AcceptEdits（非 Manual/DontAsk），孫的覆寫不生效。
    assert_eq!(grandchild.get(), PermissionMode::AcceptEdits);
}

#[test]
fn set_does_not_affect_overrides() {
    let state = PlanModeState::new(PermissionMode::Manual).with_override(PermissionMode::Auto);
    state.set(PermissionMode::Plan);
    // set 改 inner 為 Plan，get 時 inner=Plan（非 Manual/DontAsk），覆寫不生效。
    assert_eq!(state.get(), PermissionMode::Plan);
}

#[test]
fn with_override_shares_inner() {
    let state = PlanModeState::new(PermissionMode::Manual);
    let overridden = state.with_override(PermissionMode::Auto);
    assert_eq!(state.get(), PermissionMode::Manual);
    assert_eq!(overridden.get(), PermissionMode::Auto);
    // 改 state 的 inner 會反映在 overridden（共用 Arc<Mutex<>>）。
    state.set(PermissionMode::Plan);
    assert_eq!(state.get(), PermissionMode::Plan);
    // overridden 的 inner 也是 Plan（非 Manual/DontAsk），覆寫 Auto 不生效。
    assert_eq!(overridden.get(), PermissionMode::Plan);
}
