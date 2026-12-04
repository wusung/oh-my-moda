//! Tests for background mode (SA-036)
//! REQ-036-background.md AC-036-01 / AC-036-02

use assert_cmd::Command;
use predicates::prelude::*;

/// AC-036-01: `omd --background --print "test"` must print "Background mode started"
/// and then produce the same output as running without `--background`.
#[test]
fn background_flag_prints_banner_and_continues() {
    Command::cargo_bin("omd")
        .unwrap()
        .args(["--background", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Background mode started"))
        .stdout(predicate::str::contains("test"));
}

/// AC-036-02: `omd --print "test"` (no --background) must not print the banner.
#[test]
fn no_background_flag_has_no_banner() {
    Command::cargo_bin("omd")
        .unwrap()
        .args(["--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains("test"))
        .stdout(predicate::str::contains("Background mode started").not());
}
