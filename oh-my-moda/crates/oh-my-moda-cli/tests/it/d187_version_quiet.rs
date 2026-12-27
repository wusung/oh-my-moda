//! D-187：`--version`／`--help` 不登記工作目錄，stderr 必須為空（部署預檢以 `2>&1` 合併輸出比對版號）。

use assert_cmd::Command;
use predicates::prelude::*;

fn expected_version_line() -> String {
    format!("{} (oh my jet)\n", env!("CARGO_PKG_VERSION"))
}

/// HOME 未設：`--version` 的 stdout 恰一行版號、stderr 為空、exit 0。
#[test]
fn version_without_home_has_empty_stderr() {
    Command::cargo_bin("ommd")
        .unwrap()
        .env_remove("HOME")
        .env_remove("XDG_STATE_HOME")
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()))
        .stderr(predicate::str::is_empty());
}

/// HOME 已設：`--version` 的 stderr 仍為空。
#[test]
fn version_with_home_has_empty_stderr() {
    let home = tempfile::tempdir().unwrap();
    Command::cargo_bin("ommd")
        .unwrap()
        .env("HOME", home.path())
        .env_remove("XDG_STATE_HOME")
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::diff(expected_version_line()))
        .stderr(predicate::str::is_empty());
}

/// HOME 未設：`--help` 的 stderr 為空、exit 0。
#[test]
fn help_without_home_has_empty_stderr() {
    Command::cargo_bin("ommd")
        .unwrap()
        .env_remove("HOME")
        .env_remove("XDG_STATE_HOME")
        .arg("--help")
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}
