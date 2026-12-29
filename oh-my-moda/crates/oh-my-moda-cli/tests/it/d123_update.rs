//! D-123：`ommd update` 以本機假發佈端與沙盒內的執行檔實跑（不碰已安裝的 ommd）。
#![cfg(unix)]

use sha2::Digest;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const NEW_VERSION: &str = "999.0.0";

/// 假的新版執行檔：`--version` 印出新版號的 shell script。
fn payload() -> Vec<u8> {
    let pad = "#".repeat(4096);
    format!("#!/bin/sh\necho 'oh-my-moda-cli {NEW_VERSION}'\nexit 0\n{pad}\n").into_bytes()
}

fn sha256(data: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(data))
}

/// 假發佈端送出執行檔的方式。
#[derive(Clone, Copy)]
enum Delivery {
    Full,
    /// 宣告完整長度，只送一半就斷線。
    Truncated,
    /// 分 23 段、每段間隔 500 ms（總時間略超過 10 秒）。
    Slow,
}

fn send_binary(stream: &mut TcpStream, delivery: Delivery) -> std::io::Result<()> {
    let data = payload();
    write!(stream, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", data.len())?;
    match delivery {
        Delivery::Full => stream.write_all(&data),
        Delivery::Truncated => stream.write_all(&data[..data.len() / 2]),
        Delivery::Slow => {
            for (i, part) in data.chunks(data.len().div_ceil(23)).enumerate() {
                if i > 0 {
                    std::thread::sleep(Duration::from_millis(500));
                }
                stream.write_all(part)?;
                stream.flush()?;
            }
            Ok(())
        }
    }
}

/// 啟動假發佈端；回傳（latest 端點, 收到的請求數）。
fn serve(version: &str, sha: String, delivery: Delivery) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let latest = serde_json::json!({"version": version, "url": format!("{base}/ommd"), "sha256": sha}).to_string();
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            counter.fetch_add(1, Ordering::SeqCst);
            let mut req = Vec::new();
            let mut buf = [0u8; 1024];
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(n) if n > 0 => req.extend_from_slice(&buf[..n]),
                    _ => break,
                }
            }
            let _ = if req.starts_with(b"GET /latest ") {
                write!(stream, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{latest}", latest.len())
            } else {
                send_binary(&mut stream, delivery)
            };
        }
    });
    (format!("{base}/latest"), hits)
}

struct Sandbox {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
    before: (u64, u64, i64),
}

impl Sandbox {
    fn new() -> Self {
        // 與 target 同一檔案系統，可用 hard link（更新只做 rename，不會寫入原 inode）。
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let exe = dir.path().join("ommd");
        if std::fs::hard_link(BIN, &exe).is_err() {
            std::fs::copy(BIN, &exe).unwrap();
        }
        let before = identity(&exe);
        Sandbox { dir, home: tempfile::tempdir().unwrap(), before }
    }

    fn exe(&self) -> PathBuf {
        self.dir.path().join("ommd")
    }

    fn command(&self, exe: &Path) -> Command {
        let mut cmd = Command::new(exe);
        cmd.env("HOME", self.home.path())
            .env_remove("OMMD_UPDATE_ENDPOINT")
            .env_remove("OMMD_UPDATE_PACKAGE_MANAGER")
            .current_dir(self.home.path())
            .stdin(Stdio::null());
        cmd
    }

    fn update(&self, envs: &[(&str, &str)]) -> Output {
        self.command(&self.exe()).arg("update").envs(envs.iter().copied()).output().unwrap()
    }

    fn version_of(&self, exe: &Path) -> String {
        let out = self.command(exe).arg("--version").output().unwrap_or_else(|e| panic!("無法執行 {}：{e}", exe.display()));
        assert!(out.status.success(), "{}: {out:?}", exe.display());
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// 執行檔原封不動、可執行，且目錄內沒有殘留檔案。
    fn assert_untouched(&self) {
        assert_eq!(identity(&self.exe()), self.before, "執行檔不得被改動");
        let names: Vec<_> = std::fs::read_dir(self.dir.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["ommd"], "不得留下暫存檔或備份");
        self.version_of(&self.exe());
    }
}

fn identity(path: &Path) -> (u64, u64, i64) {
    let m = std::fs::metadata(path).unwrap();
    (m.ino(), m.len(), m.mtime())
}

/// `--version` 輸出中的版號。新版格式為「0.1.0 (oh my jet)」，舊版為「oh-my-moda-cli 0.1.0」。
fn number(version: &str) -> &str {
    version.split_whitespace().find(|w| w.starts_with(|c: char| c.is_ascii_digit())).unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn updated_binary_is_executable_and_prev_still_runs() {
    for subcommand in ["update", "upgrade"] {
        let sb = Sandbox::new();
        let old_version = sb.version_of(&sb.exe());
        let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Full);
        let out = sb.command(&sb.exe()).arg(subcommand).env("OMMD_UPDATE_ENDPOINT", &endpoint).output().unwrap();
        assert!(out.status.success(), "{subcommand}: {}", stderr(&out));
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains(number(&old_version)) && stdout.contains(NEW_VERSION), "{stdout}");
        let mode = std::fs::metadata(sb.exe()).unwrap().permissions().mode();
        assert_eq!(mode & 0o100, 0o100, "新檔必須可執行，mode={mode:o}");
        assert_eq!(sb.version_of(&sb.exe()), format!("oh-my-moda-cli {NEW_VERSION}"));
        assert_eq!(sb.version_of(&sb.dir.path().join("ommd.prev")), old_version);
    }
}

#[test]
fn same_version_is_up_to_date() {
    let sb = Sandbox::new();
    let version = sb.version_of(&sb.exe());
    let (endpoint, hits) = serve(number(&version), sha256(&payload()), Delivery::Full);
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint)]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("已是最新"), "{out:?}");
    assert_eq!(hits.load(Ordering::SeqCst), 1, "不得下載");
    sb.assert_untouched();
}

#[test]
fn unreachable_endpoint_fails_quickly() {
    let sb = Sandbox::new();
    // Port 1 永遠不會被 `:0` 配發，故不會與平行測試的 mock server 撞埠。
    let start = Instant::now();
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", "http://127.0.0.1:1/latest")]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("網路錯誤"), "{}", stderr(&out));
    assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
    sb.assert_untouched();
}

#[test]
fn slow_download_over_ten_seconds_succeeds() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Slow);
    let start = Instant::now();
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint)]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(start.elapsed() > Duration::from_secs(10), "測試須涵蓋超過 10 秒的下載：{:?}", start.elapsed());
    assert_eq!(sb.version_of(&sb.exe()), format!("oh-my-moda-cli {NEW_VERSION}"));
}

#[test]
fn checksum_mismatch_keeps_old_binary() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, "0".repeat(64), Delivery::Full);
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint)]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("SHA-256"), "{}", stderr(&out));
    sb.assert_untouched();
}

#[test]
fn interrupted_download_keeps_old_binary() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Truncated);
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint)]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    sb.assert_untouched();
}

#[test]
fn unparsable_remote_version_is_an_error() {
    let sb = Sandbox::new();
    let (endpoint, hits) = serve("abc", sha256(&payload()), Delivery::Full);
    let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint)]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert!(stderr(&out).contains("版本解析錯誤"), "{}", stderr(&out));
    assert_eq!(hits.load(Ordering::SeqCst), 1, "不得下載");
    sb.assert_untouched();
}

#[test]
fn unset_or_empty_endpoint_explains_and_changes_nothing() {
    for envs in [&[][..], &[("OMMD_UPDATE_ENDPOINT", "")][..]] {
        let sb = Sandbox::new();
        let version = sb.version_of(&sb.exe());
        let version = number(&version);
        let out = sb.update(envs);
        let err = stderr(&out);
        assert_eq!(out.status.code(), Some(1), "{envs:?}: {err}");
        assert!(err.contains("不提供自動更新") && err.contains(version), "{envs:?}: {err}");
        assert!(err.contains("https://github.com/wusung/oh-my-moda/releases"), "{envs:?}: {err}");
        sb.assert_untouched();
    }
}

#[test]
fn package_manager_install_is_not_modified() {
    let sb = Sandbox::new();
    let (endpoint, hits) = serve(NEW_VERSION, sha256(&payload()), Delivery::Full);
    for envs in [
        &[("OMMD_UPDATE_PACKAGE_MANAGER", "brew"), ("OMMD_UPDATE_ENDPOINT", endpoint.as_str())][..],
        &[("OMMD_UPDATE_PACKAGE_MANAGER", "brew")][..],
    ] {
        let out = sb.update(envs);
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(String::from_utf8_lossy(&out.stdout).contains("brew update ommd"), "{out:?}");
    }
    assert_eq!(hits.load(Ordering::SeqCst), 0, "不得發出請求");
    sb.assert_untouched();
}

/// SA-403（REQ-340 FR-340-04）：新版高於組織允許的上限時不下載；等於上限時照常更新。
#[test]
fn versions_above_the_organization_maximum_are_skipped() {
    for (maximum, updated) in [("998.0.0", false), (NEW_VERSION, true)] {
        let sb = Sandbox::new();
        let managed = sb.home.path().join("managed.json");
        std::fs::write(&managed, serde_json::json!({"requiredMaximumVersion": maximum}).to_string()).unwrap();
        let (endpoint, hits) = serve(NEW_VERSION, sha256(&payload()), Delivery::Full);
        let out = sb.update(&[("OMMD_UPDATE_ENDPOINT", &endpoint), ("OMMD_MANAGED_SETTINGS_FILE", managed.to_str().unwrap())]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success(), "{maximum}: {text}{}", stderr(&out));
        assert_eq!(hits.load(Ordering::SeqCst), if updated { 2 } else { 1 }, "{maximum}：請求數");
        if updated {
            assert!(sb.version_of(&sb.exe()).contains(NEW_VERSION), "{text}");
        } else {
            assert!(text.contains(NEW_VERSION) && text.contains("最高版本 998.0.0"), "{text}");
            sb.assert_untouched();
        }
    }
}
