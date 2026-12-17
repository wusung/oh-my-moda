//! Integration tests for `ommd doctor` (REQ-065).
//!
//! Runs the real `ommd doctor` binary. `cargo run` is blocked locally by
//! cargo-gate (builds are done by GitHub Actions); `cargo test` is the
//! permitted local path, which is what these tests use.

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn doctor_prints_identity_fields_and_exits_zero() {
    // AC-065-01: version, commit hash, platform, install path, no error.
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("ommd doctor"))
        .stdout(predicate::str::contains("==========="))
        .stdout(predicate::str::contains("Version:"))
        .stdout(predicate::str::contains("Commit:"))
        .stdout(predicate::str::contains("Platform:"))
        .stdout(predicate::str::contains("Install path:"))
        .stdout(predicate::str::contains("Install method:"))
        .stdout(predicate::str::contains("Settings:"));
}

#[test]
fn doctor_prints_all_required_check_sections() {
    // AC-065-02 / AC-065-03 / FR-065-04 / FR-065-05.
    // AC-065-03：env=1 才顯示 Auto-updates: disabled，此處自行設定，讓斷言不依賴 CI shell 環境。
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("doctor")
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .assert()
        .success()
        .stdout(predicate::str::contains("Search:"))
        .stdout(predicate::str::contains("  Available: yes"))
        .stdout(predicate::str::contains("Auto-updates: disabled"))
        .stdout(predicate::str::contains("API connectivity:"))
        .stdout(predicate::str::contains("Remote control:"))
        .stdout(predicate::str::contains("  Available:"))
        .stdout(predicate::str::contains("  Authorized keys:"))
        .stdout(predicate::str::contains("  Feature flags: none"))
        .stdout(predicate::str::contains("Organization policy:"))
        .stdout(predicate::str::contains("Subscription verification:"));
}

#[test]
fn doctor_disables_traffic_tests_when_env_set() {
    // AC-065-03: Auto-updates: disabled and no API connectivity test.
    Command::cargo_bin("ommd")
        .unwrap()
        .arg("doctor")
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .assert()
        .success()
        .stdout(predicate::str::contains("Auto-updates: disabled"))
        .stdout(predicate::str::contains(
            "API connectivity: skipped (CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1)",
        ));
}

#[test]
fn doctor_boolean_values_use_yes_no() {
    // NFR-065-02: consistent boolean representation (yes/no, not true/false).
    let output = Command::cargo_bin("ommd")
        .unwrap()
        .arg("doctor")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8_lossy(&output);
    for line in text.lines() {
        if line.contains("Available:") || line.contains("Authorized keys:") {
            assert!(
                line.contains("yes") || line.contains("no"),
                "boolean line must use yes/no: {line}"
            );
        }
    }
}

