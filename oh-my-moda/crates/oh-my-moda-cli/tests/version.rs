//! Integration tests for `-v` / `--version` (REQ-059, AC-059-01..04)

use assert_cmd::Command;
use predicates::prelude::*;

fn expected_version_line() -> String {
    format!("{} {}\n", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// AC-059-01 / AC-059-03: `ommd --version` prints exactly one version line and exits 0.
#[test]
fn version_flag_long_prints_version_and_exits_zero() {
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()))
        .stderr(predicate::str::is_empty());
}

/// AC-059-02 / AC-059-03: `ommd -v` prints the same version line and exits 0.
#[test]
fn version_flag_short_prints_version_and_exits_zero() {
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("-v")
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()))
        .stderr(predicate::str::is_empty());
}

/// Regression guard: the pre-existing `-V` short flag keeps working.
#[test]
fn version_flag_capital_v_still_works() {
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("-V")
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()));
}

/// AC-059-04: `--version` combined with another flag wins and prints only the version.
#[test]
fn version_flag_takes_precedence_over_other_flags() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["--version", "--safe-mode"])
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()))
        .stderr(predicate::str::is_empty());
}
