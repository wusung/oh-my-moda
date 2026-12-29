//! SA-336 C：`network_mode` 單元測試（沙箱網路依實際生效的權限模式判斷）。
//! `block_gate.rs` 內只宣告 `#[cfg(test)] mod tests;`，內容在此檔。

use super::*;
use oh_my_moda_config::permission_gate::GateState;
use oh_my_moda_config::settings::{PermissionMode, Settings};

fn settings() -> Settings {
    Settings::default()
}

fn bypass_on() -> Settings {
    let mut s = Settings::default();
    s.disable_bypass_gate = GateState { enabled: true, ..Default::default() };
    s
}

fn auto_on() -> Settings {
    let mut s = Settings::default();
    s.disable_auto_gate = GateState { enabled: true, ..Default::default() };
    s
}

#[test]
fn plan_with_session_bypass_and_bypass_gate_off_uses_bypass() {
    // C-2：plan 模式、會話底層 bypassPermissions、bypass 閘門未關閉 → BypassPermissions。
    let mut s = settings();
    s.permissions.mode = PermissionMode::BypassPermissions;
    assert_eq!(
        network_mode(PermissionMode::Plan, &s),
        PermissionMode::BypassPermissions
    );
}

#[test]
fn plan_with_session_bypass_and_bypass_gate_on_uses_manual() {
    // bypass 閘門啟用時，plan 不能退化為 bypass；apply_gate 降為 Manual。
    let mut s = bypass_on();
    s.permissions.mode = PermissionMode::BypassPermissions;
    assert_eq!(network_mode(PermissionMode::Plan, &s), PermissionMode::Manual);
}

#[test]
fn plan_with_session_manual_uses_manual() {
    let mut s = settings();
    s.permissions.mode = PermissionMode::Manual;
    assert_eq!(network_mode(PermissionMode::Plan, &s), PermissionMode::Manual);
}

#[test]
fn auto_with_auto_gate_on_uses_manual() {
    // C-1：auto 模式且 auto 閘門啟用 → Manual。
    let s = auto_on();
    assert_eq!(network_mode(PermissionMode::Auto, &s), PermissionMode::Manual);
}

#[test]
fn auto_with_auto_gate_off_stays_auto() {
    assert_eq!(network_mode(PermissionMode::Auto, &settings()), PermissionMode::Auto);
}

#[test]
fn manual_stays_manual() {
    assert_eq!(network_mode(PermissionMode::Manual, &settings()), PermissionMode::Manual);
}

#[test]
fn dontask_stays_dontask() {
    assert_eq!(network_mode(PermissionMode::DontAsk, &settings()), PermissionMode::DontAsk);
}

#[test]
fn manual_stays_manual_via_default() {
    assert_eq!(network_mode(PermissionMode::Manual, &settings()), PermissionMode::Manual);
}

#[test]
fn acceptedits_stays_acceptedits() {
    assert_eq!(network_mode(PermissionMode::AcceptEdits, &settings()), PermissionMode::AcceptEdits);
}
