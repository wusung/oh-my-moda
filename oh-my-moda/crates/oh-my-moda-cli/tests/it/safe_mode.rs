//! Integration tests for --safe-mode (REQ-051, AC-051-01..04)

use assert_cmd::Command;
use predicates::prelude::*;
use crate::common;
/// AC-051-01: `ommd --safe-mode --version` prints normal version info.
#[test]
fn safe_mode_version_shows_version() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args(["--safe-mode", "--version"])
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

/// AC-051-04: safe mode prints an explicit indicator on startup.
#[test]
fn safe_mode_prints_indicator() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args(["--safe-mode", "--print", "hello"])
        .assert()
        .success()
        .stderr(
            predicate::str::contains("Safe mode")
                .and(predicate::str::contains("custom configuration")),
        );
}

/// AC-051-03: basic functionality still works in safe mode.
#[test]
fn safe_mode_print_still_works() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args(["--safe-mode", "--print", "hello"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello"));
}

/// AC-051-02 (plugins): a nonexistent --plugin-dir must NOT fail in safe mode;
/// the plugin is ignored instead of validated/loaded.
#[test]
fn safe_mode_ignores_plugin_dir() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args([
        "--safe-mode",
        "--plugin-dir",
        "/nonexistent/path/to/plugins",
        "--print",
        "hello",
    ])
    .assert()
    .success()
    .stderr(predicate::str::contains("Safe mode"))
    .stdout(predicate::str::contains("hello"));
}

/// Control: without --safe-mode, an invalid --plugin-dir still fails fast.
#[test]
fn without_safe_mode_invalid_plugin_dir_fails() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args([
        "--plugin-dir",
        "/nonexistent/path/to/plugins",
        "--print",
        "hello",
    ])
    .assert()
    .failure();
}

/// AC-051-04 (negative control): normal startup does not print the safe-mode indicator.
#[test]
fn no_safe_mode_no_indicator() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd.args(["--print", "hello"])
        .assert()
        .success()
        .stderr(predicate::str::contains("Safe mode").not());
}
