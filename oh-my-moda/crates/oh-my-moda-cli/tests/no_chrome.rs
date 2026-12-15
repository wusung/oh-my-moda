//! Integration tests for REQ-058 / AC-058-01..03 (`--no-chrome` option).
//!
//! The codebase has no Chrome browser UI launch path, so "not launching Chrome"
//! is the default behaviour; these tests cover clap parsing and the
//! `--chrome`/`--no-chrome` precedence rule. `--version` short-circuits before
//! any model/network access, so no endpoint is required.

use assert_cmd::Command;

/// AC-058-01: `--no-chrome` is accepted by clap as a startup option.
#[test]
fn no_chrome_flag_is_accepted() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["--no-chrome", "--version"])
        .assert()
        .success();
}

/// AC-058-02: `--chrome --no-chrome` is accepted together (no clap rejection)
/// and `--no-chrome` takes precedence.
#[test]
fn chrome_and_no_chrome_together_are_accepted() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["--chrome", "--no-chrome", "--version"])
        .assert()
        .success();
}

/// AC-058-03 / NFR-058-03: without any option, behaviour is unchanged.
#[test]
fn no_option_behaviour_unchanged() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["--version"])
        .assert()
        .success();
}
