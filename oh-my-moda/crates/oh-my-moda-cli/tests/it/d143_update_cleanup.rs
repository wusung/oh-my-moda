//! D-143：`ommd update` 被中斷時清理自己的暫存檔，下次更新清除殘留。
//! 驗收：下載中送 SIGINT 後沒有暫存檔；送 SIGKILL 後下一次更新會清掉；
//!       另一個更新執行中時不刪它的暫存檔；三種情況舊檔都可執行。
#![cfg(unix)]

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use sha2::Digest;

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const NEW_VERSION: &str = "999.0.0";

fn payload() -> Vec<u8> {
    let pad = "#".repeat(4096);
    format!("#!/bin/sh\necho 'oh-my-moda-cli {NEW_VERSION}'\nexit 0\n{pad}\n").into_bytes()
}

fn sha256(data: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(data))
}

#[derive(Copy, Clone)]
enum Delivery {
    Full,
    Truncated,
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

fn serve(version: &str, sha: String, delivery: Delivery) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let latest = serde_json::json!({"version": version, "url": format!("{base}/ommd"), "sha256": sha}).to_string();
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_for_return = Arc::clone(&hits);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let hits = Arc::clone(&hits);
            let latest = latest.clone();
            let delivery = delivery;
            std::thread::spawn(move || {
                hits.fetch_add(1, Ordering::SeqCst);
                let mut req = Vec::new();
                let mut buf = [0u8; 1024];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match stream.read(&mut buf) {
                        Ok(n) if n > 0 => req.extend_from_slice(&buf[..n]),
                        _ => break,
                    }
                }
                let _ = if req.starts_with(b"GET /latest ") {
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{latest}",
                        latest.len()
                    )
                } else {
                    send_binary(&mut stream, delivery)
                };
            });
        }
    });
    (format!("{base}/latest"), hits_for_return)
}

struct Sandbox {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let exe = dir.path().join("ommd");
        if fs::hard_link(BIN, &exe).is_err() {
            fs::copy(BIN, &exe).unwrap();
        }
        Sandbox { dir, home: tempfile::tempdir().unwrap() }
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

    /// 等待目錄中出現指定 pid 的 `.new.tmp` 暫存檔，最多等 10 秒。
    fn wait_for_temp(&self, pid: u32) -> Option<PathBuf> {
        let end = Instant::now() + Duration::from_secs(10);
        let expected = format!(".ommd-update-{pid}.new.tmp");
        while Instant::now() < end {
            if let Ok(entries) = fs::read_dir(self.dir.path()) {
                for entry in entries.flatten() {
                    if entry.file_name().to_str() == Some(&expected) {
                        return Some(entry.path());
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        None
    }

    /// 目錄中所有 `.new.tmp` 檔名。
    fn new_temps(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.ends_with(".new.tmp"))
            .collect();
        names.sort();
        names
    }

    /// 執行檔仍可執行且輸出版本。
    fn version_of(&self, exe: &Path) -> String {
        let out = self.command(exe).arg("--version").output().unwrap_or_else(|e| {
            panic!("無法執行 {}：{e}", exe.display())
        });
        assert!(out.status.success(), "{}: {out:?}", exe.display());
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// 執行檔原封不動且可執行，目錄內沒有殘留暫存檔。
    fn assert_untouched(&self) {
        let names = self.new_temps();
        assert!(names.is_empty(), "不得留下暫存檔：{names:?}");
        self.version_of(&self.exe());
    }
}

fn number(version: &str) -> &str {
    version
        .split_whitespace()
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .unwrap()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// 下載中送 SIGINT：子行程非零結束、沒有暫存檔殘留、舊檔仍可執行。
#[test]
fn sigint_during_download_removes_temp_file() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Slow);

    let mut child = sb
        .command(&sb.exe())
        .arg("update")
        .env("OMMD_UPDATE_ENDPOINT", &endpoint)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ommd update");

    let temp = sb.wait_for_temp(child.id()).expect("暫存檔應在下載中出現");
    assert!(temp.exists(), "暫存檔應存在：{temp:?}");

    // 送 SIGINT（Ctrl+C 對應的訊號）。
    Command::new("kill")
        .arg("-INT")
        .arg(child.id().to_string())
        .status()
        .expect("執行 kill -INT");

    let status = child.wait().expect("等待子行程結束");
    assert!(
        !status.success(),
        "SIGINT 中斷應非零結束，status={status:?}"
    );

    // 沒有暫存檔殘留。
    let temps = sb.new_temps();
    assert!(
        temps.is_empty(),
        "SIGINT 後不得留下 .new.tmp 暫存檔：{temps:?}"
    );

    // 舊檔仍可執行。
    assert_eq!(
        sb.version_of(&sb.exe()).contains("0.1.0"),
        true,
        "舊檔應仍可執行"
    );
}

/// 送 SIGKILL：暫存檔殘留；下一次更新會清掉；舊檔仍可執行。
#[test]
fn sigkill_then_next_update_cleans_temp() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Slow);

    let mut child = sb
        .command(&sb.exe())
        .arg("update")
        .env("OMMD_UPDATE_ENDPOINT", &endpoint)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ommd update");

    let temp = sb.wait_for_temp(child.id()).expect("暫存檔應在下載中出現");
    assert!(temp.exists(), "暫存檔應存在：{temp:?}");

    // 送 SIGKILL（強制結束，Drop 不會執行）。
    child.kill().expect("執行 kill -KILL");
    let _status = child.wait().expect("等待子行程結束");

    // 暫存檔殘留。
    assert!(temp.exists(), "SIGKILL 後暫存檔應殘留：{temp:?}");

    // 下一次更新會清掉殘留的暫存檔。
    let out = sb
        .command(&sb.exe())
        .arg("update")
        .env("OMMD_UPDATE_ENDPOINT", &endpoint)
        .output()
        .expect("執行第二次 ommd update");
    assert!(
        out.status.success(),
        "第二次更新應成功：{}",
        stderr(&out)
    );

    let temps = sb.new_temps();
    assert!(
        temps.is_empty(),
        "第二次更新後不得留下 .new.tmp 暫存檔：{temps:?}"
    );

    // 新版已安裝且可執行。
    assert!(
        sb.version_of(&sb.exe()).contains(NEW_VERSION),
        "新版應已安裝"
    );
}

/// 另一個更新執行中時不刪它的暫存檔：兩個同時下載，各自暫存檔都保留。
#[test]
fn concurrent_updates_dont_delete_each_other_temp() {
    let sb = Sandbox::new();
    let (endpoint, _) = serve(NEW_VERSION, sha256(&payload()), Delivery::Slow);

    let mut child1 = sb
        .command(&sb.exe())
        .arg("update")
        .env("OMMD_UPDATE_ENDPOINT", &endpoint)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ommd update #1");
    // #1 的暫存檔出現後才啟動 #2，確保 #2 的清理會看到它。
    let temp1 = sb.wait_for_temp(child1.id()).expect("暫存檔 #1 應出現");

    let mut child2 = sb
        .command(&sb.exe())
        .arg("update")
        .env("OMMD_UPDATE_ENDPOINT", &endpoint)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ommd update #2");

    let temp2 = sb.wait_for_temp(child2.id()).expect("暫存檔 #2 應出現");
    assert_ne!(temp1, temp2, "兩個更新的暫存檔路徑應不同");

    // 兩者都在執行中時，各自的暫存檔都應保留（不會被另一個清除）。
    std::thread::sleep(Duration::from_secs(2));
    assert!(temp1.exists(), "更新 #1 的暫存檔不應被更新 #2 清除");
    assert!(temp2.exists(), "更新 #2 的暫存檔不應被更新 #1 清除");

    // 結束兩個子行程（模擬強制中斷，暫存檔會殘留，這是正確的）。
    let _ = child1.kill();
    let _ = child2.kill();
    let _ = child1.wait();
    let _ = child2.wait();

    // 舊檔仍可執行。
    assert!(
        sb.version_of(&sb.exe()).contains("0.1.0"),
        "舊檔應仍可執行"
    );
}
