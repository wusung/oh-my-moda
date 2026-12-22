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

/// 在只含 codex 設定的隔離 HOME 執行 `import codex`，寫入目標為預設的 `~/.ommd/settings.json`。
fn import_codex(home: &TempDir, arg: &str) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env_clear()
        .env("HOME", home.path())
        .current_dir(home.path())
        .args(["import", "codex", arg]);
    cmd.assert().success()
}

/// 先以 `--dry-run` 取得 digest，再以 `--yes=<digest>` 匯入，回傳摘要。
fn confirmed_import(home: &TempDir) -> String {
    let plan = String::from_utf8(import_codex(home, "--dry-run").get_output().stdout.clone()).unwrap();
    let digest = plan.lines().find_map(|l| l.strip_prefix("Digest (--yes=<digest> requires): ")).unwrap();
    let done = import_codex(home, &format!("--yes={digest}"));
    String::from_utf8(done.get_output().stdout.clone()).unwrap()
}

// AC-068-02（SA-088 #2b）：還沒有 `~/.ommd` 目錄時，先建立目錄再寫入。
#[test]
fn ac_068_02_creates_missing_settings_dir() {
    let home = isolated_home();
    codex_home(&home);
    let dir = home.path().join(".ommd");
    assert!(!dir.exists());

    let summary = confirmed_import(&home);
    assert!(summary.contains("Imported: 1, skipped: 0"), "{summary}");
    let settings: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("settings.json")).unwrap()).unwrap();
    assert_eq!(settings["model"], "gpt-5");
}

// AC-068-04（SA-088 #4b）：保留既有值，摘要標示「略過（已存在）」。
#[test]
fn ac_068_04_existing_value_kept_and_marked_skipped() {
    let home = isolated_home();
    codex_home(&home);
    let path = home.path().join(".ommd/settings.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = r#"{"model": "my-own"}"#;
    fs::write(&path, original).unwrap();

    let summary = confirmed_import(&home);
    assert!(summary.contains("model: 略過（已存在）"), "{summary}");
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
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
