//! SA-203 Redo（rc.11 驗收 2b）與 D-216（REQ-315 FR-315-10）：模式列的文字。

use oh_my_moda_cli::render::{bottom_bar_text, fixed_bottom_status};
use oh_my_moda_config::settings::PermissionMode;

#[test]
fn status_line_shows_the_mode() {
    for (mode, label) in [
        (PermissionMode::Manual, "⏸ manual mode on"),
        (PermissionMode::Plan, "⏸ plan mode on"),
        (PermissionMode::Accept, "⏵⏵ accept edits on"),
        (PermissionMode::AcceptEdits, "⏵⏵ accept edits on"),
        (PermissionMode::Auto, "⏵⏵ auto mode on"),
        (PermissionMode::BypassPermissions, "⏵⏵ bypass permissions on"),
        (PermissionMode::DontAsk, "⏵⏵ don't ask on"),
    ] {
        assert_eq!(fixed_bottom_status(mode, 0, false), format!("  {label} (shift+tab to cycle)"));
    }
}

#[test]
fn hint_only_while_working_and_count_only_above_zero() {
    let row = |agents, working| fixed_bottom_status(PermissionMode::Plan, agents, working);
    let base = "  ⏸ plan mode on (shift+tab to cycle)";
    assert_eq!(row(0, true), format!("{base} · esc to interrupt"));
    assert_eq!(row(1, false), format!("{base} · 1 agent"));
    assert_eq!(row(2, true), format!("{base} · esc to interrupt · 2 agents"));
    assert_eq!(bottom_bar_text(PermissionMode::Plan, 1), row(1, false));
}
