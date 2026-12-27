//! Integration tests for top-level background session commands (REQ-104).
//! `ommd agents` / `attach` / `logs` / `stop` / `kill` / `rm` / `respawn`.
//! Spawns the real `ommd` binary; isolated HOME keeps the per-invocation
//! background-session store empty.

use assert_cmd::Command;
use predicates::prelude::*;
use crate::common;
const NIL_UUID: &str = "00000000-0000-0000-000000000000";

fn ommd() -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd
}

/// AC-104-01: `ommd agents` 列出背景會話並結束碼 0；無會話時印出
/// "No background sessions."
#[test]
fn agents_lists_empty_store_and_exits_zero() {
    ommd()
        .args(["agents"])
        .assert()
        .success()
        .stdout(predicate::str::contains("No background sessions."));
}

/// NFR-104-02: 附加不存在的會話，回傳明確錯誤並結束非零。
#[test]
fn attach_missing_session_reports_error() {
    ommd()
        .args(["attach", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

/// NFR-104-02: 查詢不存在會話的日誌，回傳明確錯誤並結束非零。
#[test]
fn logs_missing_session_reports_error() {
    ommd()
        .args(["logs", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

/// NFR-104-02: 停止不存在的會話，回傳明確錯誤並結束非零。
#[test]
fn stop_missing_session_reports_error() {
    ommd()
        .args(["stop", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

/// NFR-104-02: `kill` 為 `stop` 別名，不存在會話亦回報錯誤。
#[test]
fn kill_missing_session_reports_error() {
    ommd()
        .args(["kill", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

/// NFR-104-02: 移除不存在的會話，回傳明確錯誤並結束非零。
#[test]
fn rm_missing_session_reports_error() {
    ommd()
        .args(["rm", NIL_UUID])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}

/// AC-104-06: `ommd respawn` 不帶 id 時重新生成最後一個會話；無會話時
/// 回報明確訊息並結束非零。
#[test]
fn respawn_without_id_reports_when_empty() {
    ommd()
        .args(["respawn"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("No background sessions to respawn"));
}

/// `ommd --help` 曝光新的頂層背景會話子命令（Claude Code 對齊）。
#[test]
fn help_exposes_background_session_commands() {
    ommd()
        .args(["--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("agents"))
        .stdout(predicate::str::contains("attach"))
        .stdout(predicate::str::contains("logs"))
        .stdout(predicate::str::contains("stop"))
        .stdout(predicate::str::contains("kill"))
        .stdout(predicate::str::contains("rm"))
        .stdout(predicate::str::contains("respawn"));
}
