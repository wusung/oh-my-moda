//! SA-125 / REQ-116：無效權限規則在啟動時以 stderr 警告（含規則與原因），
//! 且不阻斷啟動（FR-116-04/05/06、AC-116-03/04）。
//!
//! 一律使用 mock Anthropic endpoint（127.0.0.1）與隔離 HOME，不觸碰真實
//! 網路、真實 ~/.claude/settings.json 或真實 API 金鑰。

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;
use crate::common;

fn temp_settings(tag: &str, body: &str) -> (TempDir, PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix(&format!("ommd-perm-{tag}-"))
        .tempdir()
        .expect("create temp dir");
    let file = dir.path().join("settings.json");
    fs::write(&file, body).expect("write temp settings");
    (dir, file)
}

/// AC-116-03：使用者層設定含無效規則時，啟動不被阻斷，
/// stderr 指出規則、原因與來源；有效規則不受影響。
#[test]
fn ac_116_03_invalid_rule_warns_on_stderr_and_startup_continues() {
    let (_settings_dir, settings) = temp_settings(
        "user-invalid",
        r#"{"permissions":{"allow":[],"deny":["rm -rf","Bash(rm -rf *)"]}}"#,
    );

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd.env("OMMD_SETTINGS_FILE", &settings)
        .args(["--print", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello"))
        .stderr(
            predicate::str::contains("permission rule not in effect")
                .and(predicate::str::contains("'rm -rf'"))
                .and(predicate::str::contains("not in effect: 'Bash(rm -rf *)'").not())
                .and(predicate::str::contains(settings.display().to_string())),
        );
}

/// AC-116-04：managed 層含無效規則時，啟動不被阻斷，警告指名 managed 來源。
#[test]
fn ac_116_04_managed_layer_invalid_rule_warns_and_startup_continues() {
    let (_managed_dir, managed) = temp_settings(
        "managed-invalid",
        r#"{"permissions":{"allow":["Frobnicate(x)"],"deny":[]}}"#,
    );

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd.env("OMMD_MANAGED_SETTINGS_FILE", &managed)
        .args(["--print", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello"))
        .stderr(
            predicate::str::contains("permission rule not in effect")
                .and(predicate::str::contains("'Frobnicate(x)'"))
                .and(predicate::str::contains("managed"))
                .and(predicate::str::contains(managed.display().to_string())),
        );
}

/// 只有有效規則時不得出現權限規則警告。
#[test]
fn valid_rules_produce_no_warning() {
    let (_settings_dir, settings) = temp_settings(
        "user-valid",
        r#"{"permissions":{"allow":["Read(**)"],"deny":["Bash(rm -rf *)"]}}"#,
    );

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd.env("OMMD_SETTINGS_FILE", &settings)
        .args(["--print", "hello"])
        .assert()
        .success()
        .stderr(predicate::str::contains("permission rule not in effect").not());
}
