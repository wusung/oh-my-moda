//! Tests for background mode (SA-036)
//! REQ-036-background.md AC-036-01 / AC-036-02

use assert_cmd::Command;
use predicates::prelude::*;
use crate::common;
fn ommd() -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd.timeout(std::time::Duration::from_secs(60));
    cmd
}

/// AC-036-01: `ommd --background --print "test"` must print "Background mode started"
/// and then produce the same output as running without `--background`.
#[test]
fn background_flag_prints_banner_and_continues() {
    ommd()
        .args(["--background", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Background mode started"))
        .stdout(predicate::str::contains("test"));
}

/// AC-036-02: `ommd --print "test"` (no --background) must not print the banner.
#[test]
fn no_background_flag_has_no_banner() {
    ommd()
        .args(["--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"))
        .stdout(predicate::str::contains("Background mode started").not());
}

/// AC-036-01（順序）：banner 必須出現在實際輸出之前
#[test]
fn background_banner_precedes_print_output() {
    let output = ommd()
        .args(["--background", "--print", "test"])
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let banner = stdout
        .find("Background mode started")
        .expect("banner missing");
    let body = stdout.find("test").expect("print output missing");
    assert!(banner < body, "banner must precede body, got: {:?}", stdout);
}
