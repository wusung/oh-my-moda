//! D-092：已安裝並啟用的外掛在新會話自動載入（Claude Code parity）。
//!
//! 每個測試用自己的暫存 HOME（`~/.ommd/plugins/registry.json`）與 127.0.0.1 echo stub；
//! 不碰真實 `~/.ommd`、`~/.claude` 與憑證。`OMMD_DEBUG=1` 時自動載入成功會在 stderr
//! 印 `[debug] plugins: 已自動載入 '<name>'`，作為載入與否的觀察點
//! （ommd 目前不把技能清單送進請求，見 docs/notes/swe/D-092.md）。

use assert_cmd::Command;
use std::path::Path;
use tempfile::TempDir;
use crate::common;

const LOADED: &str = "[debug] plugins: 已自動載入 'd092-plugin'";

/// 在 `root/d092-plugin/d092-skill/SKILL.md` 建立含一個技能的外掛，回傳外掛根目錄。
fn make_plugin(root: &Path) -> String {
    let skill = root.join("d092-plugin").join("d092-skill");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: d092-skill\ndescription: d092 test skill\n---\nD092 body\n").unwrap();
    root.join("d092-plugin").to_string_lossy().into_owned()
}

fn write_registry(home: &Path, content: &str) {
    let dir = home.join(".ommd").join("plugins");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("registry.json"), content).unwrap();
}

/// 暫存 HOME，registry 登錄一個指向測試外掛的條目。
fn home_with(enabled: bool) -> TempDir {
    let home = tempfile::Builder::new().prefix("ommd-d092-home-").tempdir().unwrap();
    let path = make_plugin(home.path());
    let reg = serde_json::json!({"plugins": [{
        "name": "d092-plugin", "version": "", "enabled": enabled, "source": "default",
        "installed_at": "0", "path": path,
    }]});
    write_registry(home.path(), &reg.to_string());
    home
}

/// 以暫存 HOME 執行 `ommd <extra> -p hello`，回傳 (exit code, stdout, stderr)。
fn run_print(home: &Path, extra: &[&str]) -> (i32, String, String) {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut cmd);
    cmd.env("HOME", home)
        .env("OMMD_MODEL", "moda")
        .env("OMMD_DEBUG", "1")
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .current_dir(home)
        .args(extra)
        .args(["-p", "hello"]);
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn d092_enabled_plugin_loads_in_new_print_session() {
    let home = home_with(true);
    let (code, stdout, stderr) = run_print(home.path(), &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("hello"), "stdout: {stdout}");
    assert!(stderr.contains(LOADED), "stderr: {stderr}");
}

#[test]
fn d092_plugin_install_then_new_session_loads_it() {
    let home = tempfile::Builder::new().prefix("ommd-d092-home-").tempdir().unwrap();
    let src = tempfile::Builder::new().prefix("ommd-d092-src-").tempdir().unwrap();
    let path = make_plugin(src.path());
    let mut install = Command::cargo_bin("ommd").unwrap();
    common::with_mock_env(&mut install);
    install.env("HOME", home.path()).current_dir(home.path()).args(["plugin", "install", &path]);
    let out = install.output().expect("spawn ommd plugin install");
    assert!(out.status.success(), "install stderr: {}", String::from_utf8_lossy(&out.stderr));
    let reg = std::fs::read_to_string(home.path().join(".ommd/plugins/registry.json")).unwrap();
    assert!(reg.contains("\"path\""), "registry must record the install path: {reg}");
    let (code, _stdout, stderr) = run_print(home.path(), &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stderr.contains(LOADED), "stderr: {stderr}");
}

#[test]
fn d092_disabled_plugin_not_loaded() {
    let home = home_with(false);
    let (code, _stdout, stderr) = run_print(home.path(), &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!stderr.contains("d092-plugin"), "stderr: {stderr}");
}

#[test]
fn d092_safe_mode_skips_installed_plugins() {
    let home = home_with(true);
    let (code, _stdout, stderr) = run_print(home.path(), &["--safe-mode"]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!stderr.contains(LOADED), "stderr: {stderr}");
}

#[test]
fn d092_bare_skips_installed_plugins() {
    let home = home_with(true);
    let (code, _stdout, stderr) = run_print(home.path(), &["--bare"]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!stderr.contains(LOADED), "stderr: {stderr}");
}

#[test]
fn d092_broken_registry_warns_and_session_continues() {
    let home = tempfile::Builder::new().prefix("ommd-d092-home-").tempdir().unwrap();
    write_registry(home.path(), "{not json");
    let (code, stdout, stderr) = run_print(home.path(), &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("hello"), "stdout: {stdout}");
    assert!(stderr.contains("Warning: 略過已安裝外掛的自動載入"), "stderr: {stderr}");
}

#[test]
fn d092_missing_plugin_dir_warns_and_session_continues() {
    let home = home_with(true);
    std::fs::remove_dir_all(home.path().join("d092-plugin")).unwrap();
    let (code, stdout, stderr) = run_print(home.path(), &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("hello"), "stdout: {stdout}");
    assert!(stderr.contains("外掛 'd092-plugin' 自動載入失敗"), "stderr: {stderr}");
}
