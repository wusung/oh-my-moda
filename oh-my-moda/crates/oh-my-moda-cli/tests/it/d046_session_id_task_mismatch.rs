//! D-046：`--session-id` 取用不符 task 的會話被拒絕（exit 2）前，session 檔內容不得變。
//! 被拒絕的會話不得被當成「最近使用過」（runs 不累計、last_used_unix 不更新）。

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    crate::common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

/// 建立一個以 task 目錄命名的 cwd（`D-001-aaa` 等），並回傳其路徑。
fn task_dir(prefix: &str) -> TempDir {
    TempDir::new().unwrap()
}

/// 讀取會話紀錄的 runs 與 last_used_unix。
fn snapshot(sessions: &TempDir, uuid: &str) -> (u64, u64) {
    let raw = fs::read_to_string(sessions.path().join(format!("{uuid}.json")))
        .expect("session record exists");
    let rec: serde_json::Value = serde_json::from_str(&raw).expect("session record is JSON");
    (
        rec["runs"].as_u64().expect("runs field"),
        rec["last_used_unix"].as_u64().expect("last_used_unix field"),
    )
}

/// D-046 被拒絕後 session 檔內容不變（runs、last_used_unix 皆不變）。
#[test]
fn d046_session_id_task_mismatch_session_file_unchanged() {
    let sessions = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440010";

    // 建立兩個 task 不同的工作樹目錄。
    let dir_a = tempfile::Builder::new()
        .prefix("D-001-aaa-")
        .tempdir()
        .unwrap();
    let dir_b = tempfile::Builder::new()
        .prefix("D-002-bbb-")
        .tempdir()
        .unwrap();

    // 第一次在 dir_a（task D-001-aaa）建立會話。
    ommd(sessions.path())
        .args(["--session-id", uuid, "--print", "first"])
        .current_dir(dir_a.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("first"));

    let (runs_before, last_used_before) = snapshot(&sessions, uuid);
    assert_eq!(runs_before, 1, "建立會話時 runs 應為 1");

    // 第二次在 dir_b（task D-002-bbb，task 不符）取用同一 session，應被拒絕（exit 2）。
    ommd(sessions.path())
        .args(["--session-id", uuid, "--print", "second"])
        .current_dir(dir_b.path())
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("task"));

    // D-046：session 檔內容不變，被拒絕的會話不得被標記為最近使用。
    let (runs_after, last_used_after) = snapshot(&sessions, uuid);
    assert_eq!(
        runs_after, runs_before,
        "被拒絕後 runs 不得累計（{runs_before} -> {runs_after}）"
    );
    assert_eq!(
        last_used_after, last_used_before,
        "被拒絕後 last_used_unix 不得更新（{last_used_before} -> {last_used_after}）"
    );
}

/// D-046 相同 task 取用正常，runs 累計 1。
#[test]
fn d046_session_id_same_task_marks_used() {
    let sessions = tempfile::tempdir().unwrap();
    let uuid = "123e4567-e89b-12d3-a456-426655440011";

    let dir_a = tempfile::Builder::new()
        .prefix("D-001-aaa-")
        .tempdir()
        .unwrap();

    ommd(sessions.path())
        .args(["--session-id", uuid, "--print", "first"])
        .current_dir(dir_a.path())
        .assert()
        .success();

    ommd(sessions.path())
        .args(["--session-id", uuid, "--print", "second"])
        .current_dir(dir_a.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("(loaded)"));

    let raw = fs::read_to_string(sessions.path().join(format!("{uuid}.json"))).unwrap();
    assert!(
        raw.contains("\"runs\": 2"),
        "同 task 取用應讓 runs 累計為 2，got: {raw}"
    );
}

/// 會話目錄還不存在時，`--session-id` 建立目錄（0700）與會話。
#[test]
fn d046_new_session_creates_the_sessions_dir() {
    let root = tempfile::tempdir().unwrap();
    let sessions = root.path().join("state/sessions");
    let uuid = "123e4567-e89b-12d3-a456-426655440012";
    ommd(&sessions)
        .args(["--session-id", uuid, "--print", "first"])
        .current_dir(root.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("(created)"));
    assert!(sessions.join(format!("{uuid}.json")).is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&sessions).unwrap().permissions().mode() & 0o777, 0o700);
    }
}
