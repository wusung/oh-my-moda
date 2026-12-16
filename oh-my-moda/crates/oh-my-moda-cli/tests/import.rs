//! 整合測試 for `ommd import` (REQ-068)，驗收 AC-068-01 / AC-068-03 / AC-068-05。

use assert_cmd::Command;
use predicates::prelude::*;
use std::env;
use std::fs;
use tempfile::TempDir;

fn isolated_home() -> TempDir {
    TempDir::new().expect("temp home")
}

fn codex_home(home: &TempDir) {
    fs::create_dir_all(home.path().join(".codex")).unwrap();
    fs::write(
        home.path().join(".codex").join("config.toml"),
        "model = \"gpt-5\"\n",
    )
    .unwrap();
}

#[test]
fn ac_068_05_invalid_source_fails_and_lists_valid_sources() {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.args(["import", "foobar"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("不明的來源"))
        .stderr(predicate::str::contains("合法來源"))
        .stderr(predicate::str::contains("codex"))
        .stderr(predicate::str::contains("gemini"))
        .stderr(predicate::str::contains("cursor"));
}

#[test]
fn ac_068_01_dry_run_lists_items_and_writes_nothing() {
    let home = isolated_home();
    let target = TempDir::new().expect("temp target");
    codex_home(&home);
    let settings_path = target.path().join("settings.json");

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .env("OMMD_SETTINGS_FILE", &settings_path)
        .args(["import", "codex", "--dry-run"]);
    let assert = cmd.assert().success();
    assert.stdout(predicate::str::contains("Import plan"))
        .stdout(predicate::str::contains("model"))
        .stdout(predicate::str::contains("Digest"))
        .stdout(predicate::str::contains(settings_path.to_str().unwrap()));
    // NFR-068-01：dry-run 不寫入任何檔案
    assert!(!settings_path.exists());
}

#[test]
fn ac_068_03_non_tty_yes_without_digest_fails() {
    let home = isolated_home();
    let target = TempDir::new().expect("temp target");
    codex_home(&home);
    let settings_path = target.path().join("settings.json");

    // bare --yes 在非互動（cargo test stdin 非 TTY）必須失敗
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .env("OMMD_SETTINGS_FILE", &settings_path)
        .args(["import", "codex", "--yes"]);
    let assert = cmd.assert().failure();
    assert.stderr(predicate::str::contains("--yes=<digest>"));
    assert!(!settings_path.exists());

    // --yes=<錯誤 digest> 亦失敗且不寫入
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .env("OMMD_SETTINGS_FILE", &settings_path)
        .args(["import", "codex", "--yes=bad-digest-0123456789abcdef"]);
    let assert = cmd.assert().failure();
    assert.stderr(predicate::str::contains("digest"));
    assert!(!settings_path.exists());
}

#[test]
fn source_not_detected_fails_with_clear_message() {
    let home = isolated_home();
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        // 環境 PATH 可能含 codex：清除，確保「未偵測到」的路徑被觸及。
        .env_remove("PATH")
        .args(["import", "codex"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("偵測不到"))
        .stderr(predicate::str::contains("codex"));
}
