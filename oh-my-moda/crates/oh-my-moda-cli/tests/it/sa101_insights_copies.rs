//! SA-101 Redo（REQ-082 AC-082-02）：連續執行兩次 `ommd insights`，
//! 目錄內須出現兩份帶時間戳副本（未設 `checkpoint` 區段時不得以 0 天清理）。
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");

#[test]
fn two_runs_leave_two_timestamped_copies() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let home = root.join("home");
    let usage = root.join("usage-data");
    std::fs::create_dir_all(&home).unwrap();
    let settings_path = root.join("settings.json");
    std::fs::write(&settings_path, "{}").unwrap();
    for _ in 0..2 {
        let out = Command::new(BIN)
            .current_dir(root)
            .env("HOME", &home)
            .env("OMMD_SETTINGS_FILE", &settings_path)
            .env("OMMD_MANAGED_SETTINGS_FILE", root.join("no-managed.json"))
            .env("OMMD_SESSIONS_DIR", root.join("sessions"))
            .env("OMMD_USAGE_DATA_DIR", &usage)
            .arg("insights")
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    }
    let copies = std::fs::read_dir(&usage)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("report-") && n.ends_with(".html"))
        .count();
    assert_eq!(copies, 2, "連續兩次應出現兩份帶時間戳副本（AC-082-02）");
    assert!(usage.join("report.html").exists());
}
