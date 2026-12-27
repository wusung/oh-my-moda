use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;
use crate::common;
fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    common::with_mock_env(&mut cmd);
    // D-064: no implicit default model any more; pin one explicitly.
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

// SA-040-a: tag a session with --pr then restore it via --from-pr <number>.
#[test]
fn from_pr_restores_tagged_session() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440000";

    ommd(dir.path())
        .args(["--session-id", uuid, "--pr", "123", "--print", "x"])
        .assert()
        .success()
        .stderr(predicate::str::contains("tagged with PR 123"));

    ommd(dir.path())
        .args(["--from-pr", "123", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Restored session: {}",
            uuid
        )))
        .stdout(predicate::str::contains("Print output: test"));
}

// SA-040-b: tag with a URL, query with the bare number (cross-format normalization).
#[test]
fn from_pr_number_query_matches_url_tag() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440001";

    ommd(dir.path())
        .args([
            "--session-id",
            uuid,
            "--pr",
            "https://github.com/foo/bar/pull/123",
            "--print",
            "x",
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("tagged with PR 123"));

    ommd(dir.path())
        .args(["--from-pr", "123", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Restored session: {}",
            uuid
        )));
}

// SA-040-c: tag with the bare number, query with the URL (reverse cross-format).
#[test]
fn from_pr_url_query_matches_number_tag() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440002";

    ommd(dir.path())
        .args(["--session-id", uuid, "--pr", "123", "--print", "x"])
        .assert()
        .success();

    ommd(dir.path())
        .args([
            "--from-pr",
            "https://github.com/foo/bar/pull/123",
            "--print",
            "test",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Restored session: {}",
            uuid
        )));
}

// SA-040-d: empty store -> exit 1, explicit "No session found" message (magic values are gone).
#[test]
fn from_pr_empty_store_errors() {
    let dir = tempfile::tempdir().unwrap();

    ommd(dir.path())
        .args(["--from-pr", "123", "--print", "test"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains(
            "No session found for PR identifier",
        ));
}

// SA-040-e: invalid identifier -> exit 2.
#[test]
fn from_pr_invalid_identifier() {
    let dir = tempfile::tempdir().unwrap();

    ommd(dir.path())
        .args(["--from-pr", "notapr", "--print", "test"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("invalid PR identifier"));
}

// SA-040-f1: --pr without --session-id -> exit 2.
#[test]
fn pr_without_session_id_errors() {
    let dir = tempfile::tempdir().unwrap();

    ommd(dir.path())
        .args(["--pr", "123", "--print", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--pr requires --session-id"));
}

// SA-040-f2: invalid --pr value -> exit 2.
#[test]
fn pr_invalid_value_errors() {
    let dir = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440003";

    ommd(dir.path())
        .args(["--session-id", uuid, "--pr", "notapr", "--print", "x"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("invalid PR identifier"));
}

// SA-040-g: two sessions tagged with the same PR -> the most recently used one is restored.
#[test]
fn from_pr_restores_most_recently_used() {
    let dir = tempfile::tempdir().unwrap();
    let older = "123e4567-e89b-12d3-a456-426655440010";
    let newer = "123e4567-e89b-12d3-a456-426655440011";

    ommd(dir.path())
        .args(["--session-id", older, "--pr", "123", "--print", "x"])
        .assert()
        .success();

    // Distinct last_used_unix values (second resolution).
    std::thread::sleep(std::time::Duration::from_secs(1));

    ommd(dir.path())
        .args(["--session-id", newer, "--pr", "123", "--print", "x"])
        .assert()
        .success();

    ommd(dir.path())
        .args(["--from-pr", "123", "--print", "test"])
        .assert()
        .success()
        .stdout(predicate::str::contains(format!(
            "Restored session: {}",
            newer
        )));
}
