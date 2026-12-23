use super::*;
use oh_my_moda_config::permission_gate::GateState;
use oh_my_moda_config::settings::PermissionPrompts;

fn gated(prompts: PermissionPrompts) -> Settings {
    let gate = |key: &str| GateState { enabled: true, source: Some("/etc/m.json".into()), key: Some(key.into()) };
    let mut s = Settings::default();
    s.permissions.prompts = prompts;
    s.disable_bypass_gate = gate("permissions.disableBypassPermissionsMode");
    s.disable_auto_gate = gate("disableAutoMode");
    s
}

#[test]
fn each_gate_warns_once_across_repeated_loads() {
    let (mut warned, mut out) = (BTreeSet::new(), Vec::new());
    let s = gated(PermissionPrompts::Auto);
    add_once(&mut warned, &s, PermissionMode::Manual, &mut out);
    add_once(&mut warned, &s, PermissionMode::BypassPermissions, &mut out);
    add_once(&mut warned, &s, PermissionMode::Auto, &mut out);
    add_once(&mut warned, &s, PermissionMode::Auto, &mut out);
    assert_eq!(
        out,
        [
            "warning: permission-mode-gate key=permissions.disableBypassPermissionsMode source=/etc/m.json requested=prompts:auto fallback=Manual",
            "warning: permission-mode-gate key=disableAutoMode source=/etc/m.json requested=Auto fallback=Manual",
        ]
    );
}

#[test]
fn settings_warning_suppresses_flag_warning_of_same_gate() {
    let line = "warning: permission-mode-gate key=permissions.disableBypassPermissionsMode source=/etc/m.json requested=BypassPermissions fallback=Manual";
    let (mut warned, mut out) = (BTreeSet::new(), vec![line.to_string()]);
    add_once(&mut warned, &gated(PermissionPrompts::User), PermissionMode::BypassPermissions, &mut out);
    assert_eq!(out, [line]);
}

#[test]
fn no_warning_when_gate_off_or_mode_allowed() {
    let (mut warned, mut out) = (BTreeSet::new(), Vec::new());
    let mut off = Settings::default();
    off.permissions.prompts = PermissionPrompts::Auto;
    add_once(&mut warned, &off, PermissionMode::BypassPermissions, &mut out);
    add_once(&mut warned, &gated(PermissionPrompts::Deny), PermissionMode::Plan, &mut out);
    assert!(out.is_empty(), "{out:?}");
}
