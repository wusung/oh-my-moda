//! Unit tests for `ommd update` (REQ-072).

use super::*;
use std::io::Read;
use std::net::TcpListener;

const NEW_BINARY: &[u8] = b"new-version-binary";

/// 假發佈端：`/latest` 回傳 `version`，其他路徑回傳執行檔；`stall` 時送出一半後不再送資料。
fn serve(version: &str, stall: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let sha = format!("{:x}", sha2::Sha256::digest(NEW_BINARY));
    let latest = serde_json::json!({"version": version, "url": format!("{base}/ommd"), "sha256": sha}).to_string();
    std::thread::spawn(move || {
        let mut held = Vec::new();
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let body = if buf[..n].starts_with(b"GET /latest ") { latest.as_bytes() } else { NEW_BINARY };
            let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", body.len());
            if stall && body == NEW_BINARY {
                let _ = stream.write_all(&body[..body.len() / 2]);
                held.push(stream); // 連線保持開啟
            } else {
                let _ = stream.write_all(body);
            }
        }
    });
    format!("{base}/latest")
}

fn sandbox() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    fs::write(&exe, b"old").unwrap();
    (dir, exe)
}

fn assert_untouched(dir: &Path) {
    let names: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["ommd"], "不得留下暫存檔或備份");
    assert_eq!(fs::read(dir.join("ommd")).unwrap(), b"old");
}

/// AC-072-07：依目前版本與發佈端版本決定是否更新（走完整流程）。
#[tokio::test]
async fn updates_only_to_newer_versions() {
    for (current, latest, expect_update) in [
        ("0.8.0-rc.16", "0.8.0", true),
        ("0.8.0-rc.16", "0.8.1", true),
        ("0.8.0-rc.16", "0.8.0-rc.17", true),
        ("0.8.0-rc.9", "0.8.0-rc.10", true),
        ("0.8.0", "v0.8.1", true),
        ("0.8.0", "0.8.0-rc.16", false),
        ("0.8.0", "0.8.0", false),
        ("0.8.0-rc.16", "0.8.0-rc.16", false),
    ] {
        let (dir, exe) = sandbox();
        let got = update_exe(&exe, current, &serve(latest, false), &TIMEOUTS).await.unwrap();
        if expect_update {
            assert_eq!(got, Outcome::Updated { version: latest.to_string() }, "{current} → {latest}");
            assert_eq!(fs::read(&exe).unwrap(), NEW_BINARY);
            assert_eq!(fs::read(dir.path().join("ommd.prev")).unwrap(), b"old");
        } else {
            assert_eq!(got, Outcome::UpToDate, "{current} → {latest}");
            assert_untouched(dir.path());
        }
    }
}

/// 任一方版號無法解析都報錯，不更新。
#[tokio::test]
async fn unparsable_version_is_an_error() {
    for (current, latest) in [("0.8.0", "abc"), ("dev", "0.8.0")] {
        let (dir, exe) = sandbox();
        let err = update_exe(&exe, current, &serve(latest, false), &TIMEOUTS).await.unwrap_err();
        assert!(matches!(err, UpdateError::VersionParse(_)), "{err}");
        assert_untouched(dir.path());
    }
}

/// AC-072-10：下載停止送資料超過逾時 → 失敗，舊檔完好。
#[tokio::test]
async fn stalled_download_times_out() {
    let (dir, exe) = sandbox();
    let timeouts = Timeouts { idle: Duration::from_millis(300), ..TIMEOUTS };
    let start = Instant::now();
    let err = update_exe(&exe, "0.8.0", &serve("0.8.1", true), &timeouts).await.unwrap_err();
    assert!(matches!(err, UpdateError::Http(_)), "{err}");
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    assert_untouched(dir.path());
}

#[test]
fn production_timeouts_match_the_requirement() {
    assert_eq!(TIMEOUTS.query, Duration::from_secs(10));
    assert_eq!(TIMEOUTS.idle, Duration::from_secs(30));
}

#[test]
fn verify_sha256_matches_and_mismatch() {
    let content = b"hello world";
    let expected = format!("{:x}", sha2::Sha256::digest(content));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file.bin");
    fs::write(&path, content).unwrap();

    assert!(verify_sha256(&path, &expected).is_ok());
    assert!(verify_sha256(
        &path,
        "0000000000000000000000000000000000000000000000000000000000000000"
    )
    .is_err());
}

#[test]
fn detect_install_method_respects_package_manager_env() {
    unsafe {
        std::env::set_var("OMMD_UPDATE_PACKAGE_MANAGER", "homebrew");
    }
    let result = detect_install_method();
    let hint = match &result {
        InstallMethod::PackageManager { hint } => hint.clone(),
        _ => panic!("expected PackageManager, got {:?}", result),
    };
    assert!(hint.contains("homebrew"));
    unsafe {
        std::env::remove_var("OMMD_UPDATE_PACKAGE_MANAGER");
    }
}

#[test]
fn atomic_replace_with_backup_creates_prev() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    fs::write(&exe, b"old-version-binary").unwrap();

    let temp = dir.path().join(".ommd-update-1.tmp");
    fs::write(&temp, b"new-version-binary").unwrap();

    let prev = dir.path().join("ommd.prev");
    atomic_replace_with_backup(&exe, &temp, &prev).unwrap();

    // 現行檔已換成新版本。
    assert_eq!(fs::read(&exe).unwrap(), b"new-version-binary");
    // .prev 備份保留舊版本。
    assert_eq!(fs::read(&prev).unwrap(), b"old-version-binary");
    // 暫存檔已被消耗。
    assert!(!temp.exists());
}

#[test]
fn atomic_replace_failure_leaves_original_intact() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("ommd");
    fs::write(&exe, b"original").unwrap();

    // temp 路徑位於不同（不存在）目錄，rename 會失敗。
    let temp = dir.path().join("nonexistent").join("temp.bin");
    let prev = dir.path().join("ommd.prev");

    atomic_replace_with_backup(&exe, &temp, &prev).unwrap_err();

    // 原始檔未被修改。
    assert_eq!(fs::read(&exe).unwrap(), b"original");
    assert!(!dir.path().join("ommd.prev").exists());
}
