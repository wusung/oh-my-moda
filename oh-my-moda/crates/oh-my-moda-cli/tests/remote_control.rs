//! Tests for remote control functionality (REQ-047, REQ-048).
//!
//! These exercise the real `validate_prefix` used by the binary (no copied
//! duplicates) plus an end-to-end CLI rejection case via `assert_cmd`.
//! The positive `--remote-control` path is intentionally NOT started here
//! because it binds a TCP port.

use assert_cmd::Command;
use predicates::str::contains;

use oh_my_moda_cli::validate::validate_prefix;

/// Valid prefixes are accepted.
#[test]
fn validate_prefix_accepts_valid_prefixes() {
    for prefix in [
        "a",
        "test-",
        "test_1",
        "test.name",
        "A-Z_a-z0-9.-_",
        &"a".repeat(64),
    ] {
        assert!(
            validate_prefix(prefix).is_ok(),
            "expected ok for {:?}",
            prefix
        );
    }
}

/// Empty prefix is rejected.
#[test]
fn validate_prefix_rejects_empty() {
    let err = validate_prefix("").unwrap_err();
    assert_eq!(
        err,
        "--remote-control-session-name-prefix must be 1-64 characters long"
    );
}

/// Prefix longer than 64 chars is rejected.
#[test]
fn validate_prefix_rejects_too_long() {
    let long = "a".repeat(65);
    let err = validate_prefix(&long).unwrap_err();
    assert_eq!(
        err,
        "--remote-control-session-name-prefix must be 1-64 characters long"
    );
}

/// Prefix containing ':' is rejected.
#[test]
fn validate_prefix_rejects_colon() {
    let err = validate_prefix("bad:prefix").unwrap_err();
    assert_eq!(
        err,
        "--remote-control-session-name-prefix only allows [A-Za-z0-9._-]"
    );
}

/// Prefix containing '/' is rejected.
#[test]
fn validate_prefix_rejects_slash() {
    let err = validate_prefix("bad/prefix").unwrap_err();
    assert_eq!(
        err,
        "--remote-control-session-name-prefix only allows [A-Za-z0-9._-]"
    );
}

/// Prefix containing whitespace is rejected.
#[test]
fn validate_prefix_rejects_whitespace() {
    let err = validate_prefix("bad prefix").unwrap_err();
    assert_eq!(
        err,
        "--remote-control-session-name-prefix only allows [A-Za-z0-9._-]"
    );
}

/// End-to-end: the real binary rejects an invalid prefix with exit code 1
/// and the exact error message on stderr. A dummy OMMD_REMOTE_KEYS is set
/// because the binary checks for authorized keys before validating the
/// prefix; validation fails before any socket is bound.
#[test]
fn cli_rejects_invalid_prefix() {
    Command::cargo_bin("ommd")
        .unwrap()
        .env("OMMD_REMOTE_KEYS", "test-key")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .timeout(std::time::Duration::from_secs(60))
        .arg("--remote-control")
        .arg("--remote-control-session-name-prefix")
        .arg("bad:prefix")
        .assert()
        .failure()
        .code(1)
        .stderr(contains(
            "--remote-control-session-name-prefix only allows [A-Za-z0-9._-]",
        ));
}
