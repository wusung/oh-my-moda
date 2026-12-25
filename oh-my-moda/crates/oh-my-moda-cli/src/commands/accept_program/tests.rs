//! Unit tests for `ommd accept-program` (REQ-108 / FR-108-01～04).

use super::*;
use std::fs;

#[test]
fn accept_and_list_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    let bin = std::env::current_exe().unwrap(); // 任一現有二進位檔當作「程式」
    let out = run_with(Some(&bin), &data_file).unwrap();
    assert!(out.contains("已受理程式"));
    assert!(out.contains(bin.to_string_lossy().as_ref()));
    assert!(out.contains("雜湊（SHA-256）"));

    let list = run_with(None, &data_file).unwrap();
    assert!(list.contains("最近變更的程式"));
    assert!(list.contains(bin.to_string_lossy().as_ref()));
    assert!(list.contains("accepted at"));

    // 重複受理同一程式以 canonical path 為主鍵，不重複條目。
    run_with(Some(&bin), &data_file).unwrap();
    let list2 = run_with(None, &data_file).unwrap();
    assert_eq!(list2.matches(bin.to_string_lossy().as_ref()).count(), 1);

    // 資料檔確實寫入磁碟。
    let raw = fs::read_to_string(&data_file).unwrap();
    assert!(raw.contains("canonical_path"));
    assert!(raw.contains("hash"));
}

#[test]
fn nonexistent_path_errors_with_clear_message() {
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    let missing = dir.path().join("no-such-program");
    let err = run_with(Some(&missing), &data_file).unwrap_err();
    assert!(err.contains("找不到程式"));
}

#[test]
fn empty_list_readable_when_no_program() {
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    let out = run_with(None, &data_file).unwrap();
    assert!(out.contains("尚無受理程式"));
    assert!(!out.contains("Error"));
}

/// SA-117 / AC-108-01：CLI 寫入的允許清單被 Bash 權限閘門讀到（受理前未放行、受理後放行）。
#[test]
fn accepted_list_is_honored_by_permission_check() {
    use oh_my_moda_config::accepted_programs::{check_command, load, Verdict};
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    let bin = std::env::current_exe().unwrap().canonicalize().unwrap();
    let cmd = format!("{} --help", bin.display());
    assert_eq!(check_command(&cmd, dir.path(), None, &load(&data_file)), Verdict::NotAccepted);
    run_with(Some(&bin), &data_file).unwrap();
    let verdict = check_command(&cmd, dir.path(), None, &load(&data_file));
    assert_eq!(verdict, Verdict::Accepted(vec![bin.to_string_lossy().into()]));
}

/// SA-117 / AC-108-02：同一秒內先後受理的程式，最近受理者必須排在前面（時間戳需含毫秒）。
#[test]
fn list_orders_same_second_acceptances_by_time() {
    assert!(now_utc().ends_with('Z') && now_utc().contains('.'));
    let dir = tempfile::tempdir().unwrap();
    let data_file = dir.path().join("accepted-programs.json");
    let doc = serde_json::json!({ "programs": [
        { "path": "/x/git", "canonical_path": "/x/git", "hash": "h1", "size": 1, "accepted_at": "2026-12-25T11:02:53.100Z" },
        { "path": "/x/qatool", "canonical_path": "/x/qatool", "hash": "h2", "size": 1, "accepted_at": "2026-12-25T11:02:53.900Z" },
    ]});
    fs::write(&data_file, doc.to_string()).unwrap();
    let list = run_with(None, &data_file).unwrap();
    assert!(list.find("/x/qatool").unwrap() < list.find("/x/git").unwrap());
}
