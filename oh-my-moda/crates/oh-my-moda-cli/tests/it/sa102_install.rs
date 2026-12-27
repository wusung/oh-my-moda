//! Integration tests for `ommd install [target]` (REQ-102, AC-102-01～03).
//!
//! 實跑 `ommd install` 子命令，對本機 mock 發行端（版面同
//! `downloads.claude.ai/claude-code-releases`）下載並安裝到暫存 HOME。
//! 回歸：Redo 2026-12-20 —— 已部署版在 async dispatch 內另建 tokio runtime，
//! panic「Cannot start a runtime from within a runtime」（exit 101）。

use assert_cmd::Command;
use sha2::Digest;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;

const STABLE: &str = "2.0.10";
const LATEST: &str = "2.0.11";
const PINNED: &str = "1.2.3";

const PLATFORMS: [&str; 6] = [
    "linux-x64",
    "linux-arm64",
    "linux-x64-musl",
    "linux-arm64-musl",
    "darwin-x64",
    "darwin-arm64",
];

fn binary_for(version: &str) -> Vec<u8> {
    format!("#!/bin/sh\necho claude-code {version}\n").into_bytes()
}

/// 建立 mock 發行端路由：stable／latest 版本字串、各版本 manifest.json 與二進位。
fn routes() -> HashMap<String, Vec<u8>> {
    let mut r = HashMap::new();
    r.insert("/stable".to_string(), format!("{STABLE}\n").into_bytes());
    r.insert("/latest".to_string(), LATEST.as_bytes().to_vec());
    for v in [STABLE, LATEST, PINNED] {
        let bin = binary_for(v);
        let sum = format!("{:x}", sha2::Sha256::digest(&bin));
        let platforms: serde_json::Map<String, serde_json::Value> = PLATFORMS
            .iter()
            .map(|p| {
                let entry = serde_json::json!({"binary": "claude", "checksum": sum, "size": bin.len()});
                (p.to_string(), entry)
            })
            .collect();
        let manifest = serde_json::json!({"version": v, "platforms": platforms});
        r.insert(format!("/{v}/manifest.json"), manifest.to_string().into_bytes());
        for p in PLATFORMS {
            r.insert(format!("/{v}/{p}/claude"), bin.clone());
        }
    }
    r
}

/// 啟動極簡 HTTP/1.1 靜態伺服器；未知路徑回 404。回傳 base URL。
fn start_release_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock release server");
    let port = listener.local_addr().unwrap().port();
    let routes = Arc::new(routes());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let routes = Arc::clone(&routes);
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match stream.read(&mut chunk) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let req = String::from_utf8_lossy(&buf);
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                let (status, body) = match routes.get(&path) {
                    Some(b) => ("200 OK", b.clone()),
                    None => ("404 Not Found", b"not found".to_vec()),
                };
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn run_install(home: &Path, endpoint: &str, target: &str) -> std::process::Output {
    Command::cargo_bin("ommd")
        .unwrap()
        .args(["install", target])
        .env("HOME", home)
        .env("OMMD_INSTALL_ENDPOINT", endpoint)
        .env("NO_PROXY", "127.0.0.1,localhost")
        .env("no_proxy", "127.0.0.1,localhost")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .timeout(std::time::Duration::from_secs(60))
        .output()
        .expect("run ommd install")
}

/// 斷言安裝成功：exit 0、無巢狀 runtime panic、launcher 指向 versions/<v> 且內容正確。
fn assert_installed(home: &Path, out: &std::process::Output, version: &str) {
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stderr.contains("Cannot start a runtime"),
        "nested runtime panic regressed:\n{stderr}"
    );
    assert_ne!(out.status.code(), Some(101), "ommd install panicked:\n{stderr}");
    assert!(out.status.success(), "install failed\nstdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(stdout.contains(version), "stdout should name version {version}:\n{stdout}");
    assert!(stderr.contains("下載"), "progress output expected (NFR-102-01):\n{stderr}");

    let installed = home.join(".local/share/claude/versions").join(version);
    assert_eq!(fs::read(&installed).unwrap(), binary_for(version));
    let launcher = home.join(".local/bin/claude");
    assert_eq!(fs::read_link(&launcher).unwrap(), installed);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&installed).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111, "installed binary must be executable");
    }
}

#[test]
fn ac_102_01_install_latest() {
    let endpoint = start_release_server();
    let home = tempfile::tempdir().unwrap();
    let out = run_install(home.path(), &endpoint, "latest");
    assert_installed(home.path(), &out, LATEST);
}

#[test]
fn ac_102_02_install_stable() {
    let endpoint = start_release_server();
    let home = tempfile::tempdir().unwrap();
    let out = run_install(home.path(), &endpoint, "stable");
    assert_installed(home.path(), &out, STABLE);
}

#[test]
fn ac_102_03_install_pinned_version() {
    let endpoint = start_release_server();
    let home = tempfile::tempdir().unwrap();
    let out = run_install(home.path(), &endpoint, PINNED);
    assert_installed(home.path(), &out, PINNED);
}

#[test]
fn install_switches_existing_launcher_to_new_version() {
    let endpoint = start_release_server();
    let home = tempfile::tempdir().unwrap();
    assert_installed(home.path(), &run_install(home.path(), &endpoint, "stable"), STABLE);
    assert_installed(home.path(), &run_install(home.path(), &endpoint, "latest"), LATEST);
    // 舊版本保留在 versions/，可回退。
    assert!(home.path().join(".local/share/claude/versions").join(STABLE).exists());
}

#[test]
fn install_unknown_version_fails_cleanly_without_touching_launcher() {
    let endpoint = start_release_server();
    let home = tempfile::tempdir().unwrap();
    assert_installed(home.path(), &run_install(home.path(), &endpoint, "stable"), STABLE);

    let out = run_install(home.path(), &endpoint, "9.9.9");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr:\n{stderr}");
    assert!(stderr.contains("9.9.9") && stderr.contains("不存在"), "stderr:\n{stderr}");
    let launcher = home.path().join(".local/bin/claude");
    assert_eq!(
        fs::read_link(&launcher).unwrap(),
        home.path().join(".local/share/claude/versions").join(STABLE)
    );
}

#[test]
fn install_rejects_invalid_target() {
    let home = tempfile::tempdir().unwrap();
    let out = run_install(home.path(), "http://127.0.0.1:9", "nightly");
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("未知的目標"));
}
