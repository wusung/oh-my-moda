//! SA-103 Redo（REQ-103 AC-103-01～04）：`--cloud` 說明文字／session ID／claude.ai URL。
//! 模型走 common::with_mock_env；session store 隔離在 tempdir。

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;
use crate::common;

const ID: &str = "75c1cee2-0ee3-4adc-86a9-e4e84c3d66b7";

fn ommd(sessions_dir: &Path) -> Command {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("OMMD_SESSIONS_DIR", sessions_dir);
    common::with_mock_env(&mut cmd);
    cmd.env("OMMD_MODEL", "moda");
    cmd
}

fn session_files(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .map(|it| it.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).count())
        .unwrap_or(0)
}

// AC-103-01（行為不變）＋AC-103-02／03：建立後以 ID 與 URL 皆附加同一會話。
#[test]
fn ac_103_create_then_attach_by_id_and_url() {
    let dir = tempfile::tempdir().unwrap();
    let out = ommd(dir.path())
        .args(["--cloud", "test session", "--print", "hello"])
        .assert()
        .success()
        .stderr(predicate::str::contains("(created for cloud)"))
        .get_output()
        .stderr
        .clone();
    let stderr = String::from_utf8_lossy(&out);
    let id = stderr
        .lines()
        .find_map(|l| l.strip_prefix("Session: ").and_then(|r| r.split_whitespace().next()))
        .expect("session id line")
        .to_string();

    ommd(dir.path())
        .args(["--cloud", &id, "--print", "test"])
        .assert()
        .success()
        .stderr(predicate::str::contains(format!("Session: {id} (loaded for cloud)")));

    ommd(dir.path())
        .args(["--cloud", &format!("https://claude.ai/code/{id}"), "--print", "test"])
        .assert()
        .success()
        .stderr(predicate::str::contains(format!("Session: {id} (loaded for cloud)")));
    assert_eq!(session_files(dir.path()), 1, "附加不得新建會話");
}

// AC-103-04：不存在的 ID／URL → 明確錯誤、exit 1、不建檔、不 panic。
#[test]
fn ac_103_04_missing_session_errors() {
    let dir = tempfile::tempdir().unwrap();
    for arg in [ID.to_string(), format!("https://claude.ai/code/{ID}")] {
        ommd(dir.path())
            .args(["--cloud", &arg, "--print", "test"])
            .assert()
            .code(1)
            .stderr(predicate::str::contains(format!("找不到雲端會話: {ID}")))
            .stderr(predicate::str::contains("panicked").not());
    }
    assert_eq!(session_files(dir.path()), 0);
}

// AC-103-04：非 claude.ai 網域、空 ID、格式不符 → 明確錯誤、exit 2、不建檔。
#[test]
fn ac_103_04_invalid_urls_error() {
    let dir = tempfile::tempdir().unwrap();
    for (arg, msg) in [
        ("https://example.com/not-a-cloud-session", "無效的雲端會話 URL"),
        ("https://claude.ai/code/", "缺少 session ID"),
        ("https://claude.ai/code/abc123", "格式無效"),
    ] {
        ommd(dir.path())
            .args(["--cloud", arg, "--print", "test"])
            .assert()
            .code(2)
            .stderr(predicate::str::contains(msg))
            .stderr(predicate::str::contains("panicked").not());
    }
    assert_eq!(session_files(dir.path()), 0);
}
