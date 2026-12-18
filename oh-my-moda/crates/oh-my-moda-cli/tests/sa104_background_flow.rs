//! REQ-104 happy path through the real `ommd` binary: agents → attach → logs →
//! stop → kill → rm → respawn on a seeded store. The store lives in a temp dir
//! via `OMMD_BACKGROUND_SESSIONS_DIR`; the user's store is never touched.
//! Error paths (unknown id, empty store) are in `tests/agents.rs`.

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;
mod common;

const OLD_ID: &str = "11111111-1111-4111-8111-111111111111";
const NEW_ID: &str = "22222222-2222-4222-8222-222222222222";

fn seed(dir: &TempDir, id: &str, name: &str, status: &str, created_unix: u64) {
    let record = serde_json::json!({
        "id": id,
        "short_id": id.replace('-', "")[..8].to_string(),
        "name": name,
        "status": status,
        "created_unix": created_unix,
        "cwd": "/tmp",
        "agent_type": "default",
    });
    std::fs::write(dir.path().join(format!("{id}.json")), record.to_string()).expect("seed");
}

fn ommd(dir: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_BACKGROUND_SESSIONS_DIR", dir.path());
    cmd
}

fn status_of(dir: &TempDir, id: &str) -> String {
    let raw = std::fs::read_to_string(dir.path().join(format!("{id}.json"))).expect("record");
    let v: serde_json::Value = serde_json::from_str(&raw).expect("json");
    v["status"].as_str().unwrap_or_default().to_string()
}

fn seeded() -> TempDir {
    let dir = TempDir::new().expect("temp dir");
    seed(&dir, OLD_ID, "old-job", "stopped", 100);
    seed(&dir, NEW_ID, "new-job", "stopped", 200);
    dir
}

/// AC-104-01: `ommd agents` lists id, name and status; exit 0.
#[test]
fn agents_lists_seeded_sessions() {
    let dir = seeded();
    ommd(&dir)
        .arg("agents")
        .assert()
        .success()
        .stdout(predicate::str::contains("ID: 11111111"))
        .stdout(predicate::str::contains("new-job"))
        .stdout(predicate::str::contains("Status: stopped"));
}

/// AC-104-02／03: attach by name marks it running; logs by short id leaves state unchanged.
#[test]
fn attach_by_name_and_logs_by_short_id() {
    let dir = seeded();
    ommd(&dir).args(["attach", "old-job"]).assert().success();
    assert_eq!(status_of(&dir, OLD_ID), "running");
    ommd(&dir)
        .args(["logs", "22222222"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Logs for session 22222222"));
    assert_eq!(status_of(&dir, NEW_ID), "stopped");
}

/// AC-104-04／05: stop and kill confirm and stop; rm confirms and deletes the record.
#[test]
fn stop_kill_then_rm() {
    let dir = seeded();
    ommd(&dir).args(["attach", OLD_ID]).assert().success();
    ommd(&dir)
        .args(["stop", OLD_ID])
        .assert()
        .success()
        .stdout(predicate::str::contains("Stopped session"));
    assert_eq!(status_of(&dir, OLD_ID), "stopped");
    ommd(&dir).args(["attach", OLD_ID]).assert().success();
    ommd(&dir).args(["kill", OLD_ID]).assert().success();
    assert_eq!(status_of(&dir, OLD_ID), "stopped");
    ommd(&dir)
        .args(["rm", OLD_ID])
        .assert()
        .success()
        .stdout(predicate::str::contains("Removed session"));
    assert!(!dir.path().join(format!("{OLD_ID}.json")).exists());
}

/// AC-104-05: rm refuses a running session with an explicit error.
#[test]
fn rm_running_session_fails() {
    let dir = seeded();
    ommd(&dir).args(["attach", NEW_ID]).assert().success();
    ommd(&dir)
        .args(["rm", NEW_ID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("stop it first"));
}

/// AC-104-06: `respawn` without id respawns the newest session; with id, that one.
#[test]
fn respawn_latest_or_given() {
    let dir = seeded();
    ommd(&dir)
        .arg("respawn")
        .assert()
        .success()
        .stdout(predicate::str::contains("Respawned session 22222222"));
    assert_eq!(status_of(&dir, NEW_ID), "running");
    assert_eq!(status_of(&dir, OLD_ID), "stopped");
    ommd(&dir).args(["respawn", "old-job"]).assert().success();
    assert_eq!(status_of(&dir, OLD_ID), "running");
}
