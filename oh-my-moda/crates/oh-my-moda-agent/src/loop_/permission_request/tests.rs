use super::may_approve;
use crate::tool::Loss;
use oh_my_moda_config::permission::protected::Hit;
use oh_my_moda_config::permission::ToolClass;
use std::path::PathBuf;

fn loss(always_ask: bool) -> Loss {
    Loss { text: "t".to_string(), detail: "d".to_string(), always_ask }
}

#[test]
fn may_approve_always_ask_is_false() {
    assert!(!may_approve(&ToolClass::AlwaysAsk("reason".to_string()), None));
    assert!(!may_approve(
        &ToolClass::AlwaysAsk("reason".to_string()),
        Some(&loss(false))
    ));
}

#[test]
fn may_approve_critical_removal_is_false() {
    assert!(!may_approve(
        &ToolClass::Guarded { hit: Hit::CriticalRemoval(PathBuf::from("/etc/passwd")), unresolvable: false },
        None
    ));
    assert!(!may_approve(
        &ToolClass::Guarded { hit: Hit::CriticalRemoval(PathBuf::from("/etc/passwd")), unresolvable: false },
        Some(&loss(false))
    ));
}

#[test]
fn may_approve_loss_always_ask_is_false() {
    assert!(!may_approve(&ToolClass::ReadOnly, Some(&loss(true))));
    assert!(!may_approve(&ToolClass::Other, Some(&loss(true))));
}

#[test]
fn may_approve_readonly_is_true() {
    assert!(may_approve(&ToolClass::ReadOnly, None));
    assert!(may_approve(&ToolClass::ReadOnly, Some(&loss(false))));
}

#[test]
fn may_approve_file_edit_is_true() {
    assert!(may_approve(&ToolClass::FileEdit, None));
    assert!(may_approve(&ToolClass::FileEdit, Some(&loss(false))));
}

#[test]
fn may_approve_guarded_protected_write_is_true() {
    assert!(may_approve(
        &ToolClass::Guarded { hit: Hit::ProtectedWrite(PathBuf::from("/etc/hosts")), unresolvable: false },
        None
    ));
    assert!(may_approve(
        &ToolClass::Guarded { hit: Hit::ProtectedWrite(PathBuf::from("/etc/hosts")), unresolvable: false },
        Some(&loss(false))
    ));
}

#[test]
fn may_approve_other_is_true() {
    assert!(may_approve(&ToolClass::Other, None));
    assert!(may_approve(&ToolClass::Other, Some(&loss(false))));
}
