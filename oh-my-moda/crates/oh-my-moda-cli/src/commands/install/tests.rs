//! Unit tests for `ommd install` (REQ-102).
//! 純函式與本機檔案測試，不發真實網路請求。

use super::*;
use std::fs;
use std::path::PathBuf;

#[test]
fn install_target_parses_stable_latest_and_version() {
    assert!(matches!(
        InstallTarget::parse("stable").unwrap(),
        InstallTarget::Stable
    ));
    assert!(matches!(
        InstallTarget::parse("latest").unwrap(),
        InstallTarget::Latest
    ));
    assert!(matches!(
        InstallTarget::parse("1.2.3").unwrap(),
        InstallTarget::Version(v) if v == "1.2.3"
    ));
}

#[test]
fn install_target_rejects_invalid() {
    assert!(InstallTarget::parse("").is_err());
    assert!(InstallTarget::parse("   ").is_err());
    assert!(matches!(
        InstallTarget::parse("stable"),
        Ok(InstallTarget::Stable)
    ));
}

#[test]
fn install_error_display_is_clear() {
    let e = InstallError::Http("連線被拒絕 (os error 111)".to_string());
    let text = format!("{e}");
    assert!(text.contains("install:"));
    assert!(text.contains("網路錯誤"));

    let e = InstallError::Target("無效的 target 'abc'：須為 stable、latest 或版本號".to_string());
    let text = format!("{e}");
    assert!(text.contains("install:"));
    assert!(text.contains("無效的 target"));

    let e = InstallError::ChecksumMismatch {
        expected: "aaa".to_string(),
        actual: "bbb".to_string(),
    };
    let text = format!("{e}");
    assert!(text.contains("SHA-256 校驗不符"));
}

#[test]
fn save_install_settings_writes_json() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join("config");
    save_install_settings(&config_dir, "2.0.0").unwrap();

    let content = fs::read_to_string(config_dir.join("install.json")).unwrap();
    let settings: InstallSettings = serde_json::from_str(&content).unwrap();
    assert_eq!(settings.version, "2.0.0");
    assert_eq!(settings.path, default_config_dir());
    assert!(!settings.installed_at.is_empty());
}

#[test]
fn default_config_dir_uses_oh_my_moda() {
    let dir = default_config_dir();
    assert!(dir.as_os_str().to_string_lossy().contains("oh-my-moda"));
}

#[test]
fn atomic_replace_with_backup_缺少現行執行檔時略過備份() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    let prev = dir.path().join("ommd.prev");
    let temp = dir.path().join("ommd.tmp");
    fs::write(&temp, b"new binary").unwrap();

    let result = atomic_replace_with_backup(&exe, &temp, &prev);
    assert!(
        result.is_ok(),
        "首次安裝現行執行檔不存在時不應失敗：{result:?}"
    );
    assert!(exe.exists());
    assert!(!prev.exists());
    assert_eq!(fs::read_to_string(&exe).unwrap(), "new binary");
}

#[test]
fn atomic_replace_with_backup_現行執行檔存在時備份並替換() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    let prev = dir.path().join("ommd.prev");
    let temp = dir.path().join("ommd.tmp");
    fs::write(&exe, b"old binary").unwrap();
    fs::write(&temp, b"new binary").unwrap();

    let result = atomic_replace_with_backup(&exe, &temp, &prev);
    assert!(result.is_ok());
    assert!(exe.exists());
    assert!(prev.exists());
    assert_eq!(fs::read_to_string(&exe).unwrap(), "new binary");
    assert_eq!(fs::read_to_string(&prev).unwrap(), "old binary");
}

/// 連線到不存在的 port 應給出明確的網路錯誤，而非 panic。
#[test]
fn download_to_file_connection_refused_is_clear_error() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("out.bin");
    let err = rt
        .block_on(download_to_file("http://127.0.0.1:1", &dest))
        .unwrap_err();
    assert!(!dest.exists());
    let text = format!("{err}");
    assert!(text.contains("install:"));
}
