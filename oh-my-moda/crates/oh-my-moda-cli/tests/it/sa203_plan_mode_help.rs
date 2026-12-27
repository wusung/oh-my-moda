//! SA-203 / REQ-203：`ommd --help` 列出 plan mode 進入途徑（/plan、--permission-mode plan、
//! EnterPlanMode／ExitPlanMode）並明示 Shift+Tab 未支援（AC-203-07）。

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn help_text() -> String {
    let out = Command::new(BIN)
        .arg("--help")
        .env("HOME", std::env::temp_dir())
        .output()
        .expect("run ommd --help");
    assert!(out.status.success(), "ommd --help exit status: {:?}", out.status);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn help_lists_plan_mode_entry_points() {
    let help = help_text();
    assert!(help.contains("PLAN MODE (REQ-203)"), "missing PLAN MODE section");
    assert!(help.contains("/plan"), "missing /plan");
    assert!(help.contains("--permission-mode plan"), "missing --permission-mode plan");
    assert!(help.contains("EnterPlanMode"), "missing EnterPlanMode");
    assert!(help.contains("ExitPlanMode"), "missing ExitPlanMode");
    assert!(help.contains("plansDirectory"), "missing plansDirectory");
}

#[test]
fn help_states_shift_tab_not_supported() {
    let help = help_text();
    let line = help
        .lines()
        .find(|l| l.contains("Shift+Tab"))
        .expect("help must mention Shift+Tab (AC-203-07)");
    assert!(line.contains("not supported"), "Shift+Tab line must say not supported: {line}");
}
