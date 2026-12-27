//! REQ-176 整合測試：`cleanupPeriodDays` 不合法 → 啟動失敗（fail-closed，AC-176-03／04）。
use std::path::PathBuf;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

fn run_with_settings(tag: &str, settings: &str) -> (i32, String, String) {
    let tmp = tempfile::tempdir().unwrap();
    let root: PathBuf = tmp.path().join(tag);
    let home = root.join("home");
    let sessions = root.join("sessions");
    std::fs::create_dir_all(&home).unwrap();
    let settings_path = root.join("settings.json");
    std::fs::write(&settings_path, settings).unwrap();
    let out = Command::new(BIN)
        .current_dir(&root)
        .env("HOME", &home)
        .env("OMMD_SETTINGS_FILE", &settings_path)
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join("no-managed.json"))
        .env("OMMD_SESSIONS_DIR", &sessions)
        .env("OMMD_BASE_URL", "http://127.0.0.1:9")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env_remove("OMMD_API_KEY")
        .env_remove("MODA_API_KEY")
        .args(["--print", "hi"])
        .stdin(Stdio::null())
        .output()
        .expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn zero_fails_startup_with_key_and_value() {
    // AC-176-03
    let (code, stdout, stderr) = run_with_settings("zero", r#"{"cleanupPeriodDays": 0}"#);
    assert_eq!(code, 1, "stderr: {stderr}");
    assert!(stderr.contains("cleanupPeriodDays") && stderr.contains('0'), "stderr: {stderr}");
    assert!(stdout.is_empty(), "stdout: {stdout}");
}

#[test]
fn string_value_fails_startup_with_key() {
    // AC-176-04
    let (code, _, stderr) = run_with_settings("string", r#"{"cleanupPeriodDays": "30"}"#);
    assert_eq!(code, 1, "stderr: {stderr}");
    assert!(stderr.contains("cleanupPeriodDays"), "stderr: {stderr}");
}
