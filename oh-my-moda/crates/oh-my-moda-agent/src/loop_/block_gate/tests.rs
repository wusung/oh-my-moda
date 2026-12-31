//! SA-336 C：沙箱網路依實際生效的權限模式判斷。

use super::*;
use oh_my_moda_config::permission_gate::GateState;

fn settings(base: PermissionMode) -> Settings {
    let mut settings = Settings::default();
    settings.permissions.mode = base;
    settings
}

fn on() -> GateState {
    GateState { enabled: true, ..Default::default() }
}

/// plan 模式只有在會話底層是 bypassPermissions 時才直接連線，停用 bypassPermissions 後不行。
#[test]
fn plan_connects_directly_only_over_bypass() {
    let mut bypass = settings(PermissionMode::BypassPermissions);
    assert_eq!(network_mode(PermissionMode::Plan, &bypass), PermissionMode::BypassPermissions);
    bypass.disable_bypass_gate = on();
    assert_eq!(network_mode(PermissionMode::Plan, &bypass), PermissionMode::Plan);
    let manual = settings(PermissionMode::Manual);
    assert_eq!(network_mode(PermissionMode::Plan, &manual), PermissionMode::Plan);
}

#[test]
fn a_disabled_mode_is_not_used() {
    let mut settings = settings(PermissionMode::Manual);
    for mode in [PermissionMode::BypassPermissions, PermissionMode::Auto] {
        assert_eq!(network_mode(mode, &settings), mode);
    }
    settings.disable_bypass_gate = on();
    settings.disable_auto_gate = on();
    for mode in [PermissionMode::BypassPermissions, PermissionMode::Auto] {
        assert_eq!(network_mode(mode, &settings), PermissionMode::Manual, "{mode:?}");
    }
}

/// 底層是 bypassPermissions 也不影響其他模式。
#[test]
fn other_modes_are_unchanged() {
    let settings = settings(PermissionMode::BypassPermissions);
    for mode in [PermissionMode::Manual, PermissionMode::DontAsk, PermissionMode::AcceptEdits] {
        assert_eq!(network_mode(mode, &settings), mode);
    }
}
