//! SA-203 Redo（rc.11 驗收 2b）：狀態行顯示目前權限模式，plan 模式含 `plan`；Manual 為 REQ-207 FR-207-04 字面（SA-210）。

use oh_my_moda_cli::render::{bottom_bar_text, fixed_bottom_status};
use oh_my_moda_config::settings::PermissionMode;

#[test]
fn status_line_shows_plan_mode() {
    let s = fixed_bottom_status(PermissionMode::Plan, 0);
    assert_eq!(s, "⏸ plan mode on · (shift+tab to cycle) esc to interrupt 0 agents");
}

#[test]
fn status_line_manual_unchanged_and_other_modes_labelled() {
    assert_eq!(
        fixed_bottom_status(PermissionMode::Manual, 2),
        "⏵⏵ (shift+tab to cycle) esc to interrupt 2 agents"
    );
    assert!(fixed_bottom_status(PermissionMode::AcceptEdits, 0).starts_with("⏵⏵ accept edits on · "));
    assert!(fixed_bottom_status(PermissionMode::BypassPermissions, 0).starts_with("⏵⏵ bypass permissions on · "));
    assert_eq!(bottom_bar_text(PermissionMode::Plan, 1), fixed_bottom_status(PermissionMode::Plan, 1));
}
