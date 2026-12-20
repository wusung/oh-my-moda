//! Integration tests for `ommd session` (REQ-219: AC-219-01..08).
//! Spawns the real `ommd` binary; the in-memory session manager is empty per
//! invocation, so list shows nothing and missing-session errors are asserted.

use assert_cmd::Command;
use predicates::prelude::*;

const NIL_UUID: &str = "00000000-0000-0000-0000-000000000000";

/// REQ-219: `ommd session --help` exposes list, attach, logs, stop, kill, rm,
/// respawn, respawn-one, create (source of requirement: ommd --help session).
#[test]
fn session_help_lists_all_subcommands() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("attach"))
        .stdout(predicate::str::contains("logs"))
        .stdout(predicate::str::contains("stop"))
        .stdout(predicate::str::contains("kill"))
        .stdout(predicate::str::contains("rm"))
        .stdout(predicate::str::contains("respawn"))
        .stdout(predicate::str::contains("respawn-one"))
        .stdout(predicate::str::contains("create"));
}

/// AC-219-01: `session list` with no parameters lists all background sessions
/// (none in a fresh invocation) and exits 0.
#[test]
fn session_list_returns_empty_list_and_exits_zero() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("No background sessions."));
}

/// NFR-219-02: attaching to a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_attach_missing_session_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "attach", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
}

/// NFR-219-02: logs of a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_logs_missing_session_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "logs", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
}

/// AC-219-06: `session respawn` without id respawns the most recent session;
/// none exists → meaningful error.
#[test]
fn session_respawn_without_id_reports_when_empty() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "respawn"])
        .assert()
        .success()
        .stderr(predicate::str::contains("No background sessions to respawn"));
}

/// AC-219-07: `session respawn-one` respawns a single session; none stopped →
/// meaningful error.
#[test]
fn session_respawn_one_without_stopped_reports_error() {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["session", "respawn-one"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "No stopped or terminated background session to respawn",
        ));
}

/// NFR-219-02: stop/rm/respawn on a missing session reports a meaningful error
/// and exits non-zero (REQ-062 FR-062-07 / AC-062-06).
#[test]
fn session_stop_kill_rm_respawn_missing_report_errors() {
    for args in [
        ["stop", NIL_UUID],
        ["kill", NIL_UUID],
        ["rm", NIL_UUID],
        ["respawn", NIL_UUID],
    ] {
        Command::cargo_bin("ommd")
            .unwrap()
            .args(["session"])
            .args(args)
            .assert()
            .failure()
            .stderr(predicate::str::contains(format!("Session not found: {NIL_UUID}")));
    }
}

