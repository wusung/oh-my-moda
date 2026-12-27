//! D-101：`-p`（含 stream-json）同樣載入 `--plugin-dir`/`--plugin-url`（與 Claude Code 對等）。
//!
//! 每個測試用自己的暫存 HOME 與 echo mock；不碰真實 `~/.ommd` 與憑證。
//! `--plugin-dir` 載入訊息印到 stderr：`Loaded {n} plugin(s) from {dir}`。

use assert_cmd::Command;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;
use zip::write::ZipWriter;
use crate::common;

const LOADED_DIR: &str = "Loaded 1 plugin(s) from";

/// 在 `root/d101-plugin/d101-skill/SKILL.md` 建立含一個技能的外掛目錄，回傳外掛根目錄。
fn make_plugin_dir(root: &Path) -> String {
    let skill = root.join("d101-plugin").join("d101-skill");
    fs::create_dir_all(&skill).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: d101-skill\ndescription: d101 test skill\n---\nD101 body\n",
    )
    .unwrap();
    root.join("d101-plugin").to_string_lossy().into_owned()
}

/// 建立一個 zip：`<root>/d101-url-plugin/d101-skill/SKILL.md`，回傳 zip 路徑。
fn make_plugin_zip(root: &Path) -> String {
    let zip_path = root.join("d101-url-plugin.zip");
    let file = fs::File::create(&zip_path).unwrap();
    let mut zw = ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default();
    zw.add_directory("d101-skill/", opts).unwrap();
    zw.start_file("d101-skill/SKILL.md", opts).unwrap();
    zw.write_all(
        b"---\nname: d101-skill\ndescription: d101 url test skill\n---\nD101 url body\n",
    )
    .unwrap();
    zw.finish().unwrap();
    zip_path.to_string_lossy().into_owned()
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

/// 本地 HTTP 伺服器：對 GET /plugin.zip 回傳給定 zip 位元組，其餘 404。回傳埠號。
fn serve_zip(zip_bytes: &[u8]) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let port = listener.local_addr().unwrap().port();
    let bytes = zip_bytes.to_vec();
    thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
            let mut buf = [0u8; 4096];
            let _ = stream.read(&mut buf);
            let body = if buf.starts_with(b"GET /plugin.zip ") {
                let head = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/zip\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    bytes.len()
                );
                head.into_bytes().into_iter().chain(bytes.iter().copied()).collect::<Vec<_>>()
            } else {
                b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n".to_vec()
            };
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    port
}

/// AC：`-p --plugin-dir <dir>` 的外掛技能可用（以 stderr 載入訊息驗證）。
#[test]
fn d101_plugin_dir_loaded_in_print_session() {
    let home = TempDir::new().unwrap();
    let plugin_dir = make_plugin_dir(home.path());
    let (code, _stdout, stderr) = run_print(home.path(), &["--plugin-dir", &plugin_dir]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stderr.contains(LOADED_DIR), "stderr should report load: {stderr}");
    assert!(
        stderr.contains(&plugin_dir),
        "stderr should echo plugin dir: {stderr}"
    );
}

/// AC：`-p --plugin-url <url>` 的外掛技能可用。
#[test]
fn d101_plugin_url_loaded_in_print_session() {
    let home = TempDir::new().unwrap();
    let zip_path = make_plugin_zip(home.path());
    let zip_bytes = fs::read(&zip_path).unwrap();
    let port = serve_zip(&zip_bytes);
    let (code, _stdout, stderr) = run_print(
        home.path(),
        &["--plugin-url", &format!("http://127.0.0.1:{port}/plugin.zip")],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stderr.contains(LOADED_DIR), "stderr should report load: {stderr}");
}

/// AC：safe mode 下 `--plugin-dir` 仍被忽略（exit 行為不變，不載入）。
#[test]
fn d101_safe_mode_skips_plugin_dir() {
    let home = TempDir::new().unwrap();
    let plugin_dir = make_plugin_dir(home.path());
    let (code, _stdout, stderr) = run_print(
        home.path(),
        &["--safe-mode", "--plugin-dir", &plugin_dir],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(
        !stderr.contains(LOADED_DIR),
        "safe mode must skip plugin load: {stderr}"
    );
}

/// AC：safe mode 下 `--plugin-url` 亦被忽略。
#[test]
fn d101_safe_mode_skips_plugin_url() {
    let home = TempDir::new().unwrap();
    let zip_path = make_plugin_zip(home.path());
    let zip_bytes = fs::read(&zip_path).unwrap();
    let port = serve_zip(&zip_bytes);
    let (code, _stdout, stderr) = run_print(
        home.path(),
        &[
            "--safe-mode",
            "--plugin-url",
            &format!("http://127.0.0.1:{port}/plugin.zip"),
        ],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(
        !stderr.contains(LOADED_DIR),
        "safe mode must skip plugin-url load: {stderr}"
    );
}

/// stream-json 亦載入 `--plugin-dir`（-p 含 stream-json）。
#[test]
fn d101_plugin_dir_loaded_in_stream_json() {
    let home = TempDir::new().unwrap();
    let plugin_dir = make_plugin_dir(home.path());
    let (code, _stdout, stderr) = run_print(
        home.path(),
        &["--plugin-dir", &plugin_dir, "--output-format", "stream-json"],
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(
        stderr.contains(LOADED_DIR),
        "stream-json should report load: {stderr}"
    );
}
