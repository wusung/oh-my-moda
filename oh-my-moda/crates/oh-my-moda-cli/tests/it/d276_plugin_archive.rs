//! D-276：`ommd plugin install <url>.zip` / `<path>.zip` 先將 zip 內容存到 ommd
//! 管理的安裝目錄再登記，下一個會話仍可載入；刪除原 zip 不影響。
//!
//! 每個測試用自己的暫存 HOME（`~/.ommd/plugins/registry.json`），不碰真實
//! `~/.ommd`。本機 zip 放在獨立 temp dir，安裝後刪除以驗證「原檔刪除不影響」。

use assert_cmd::Command;
use serde_json::json;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use zip::ZipWriter;

use crate::common::with_mock_env;

/// 啟動極簡 HTTP/1.1 靜態伺服器，只回 `/plugin.zip`（zip bytes），其餘 404。
/// 回傳 base URL。
fn start_zip_server(zip_bytes: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock zip server");
    let port = listener.local_addr().unwrap().port();
    let bytes = Arc::new(zip_bytes);
    std::thread::spawn(move || {
        for stream in listener.incoming().take(8) {
            let Ok(mut stream) = stream else { break };
            let bytes = Arc::clone(&bytes);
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
                if path == "/plugin.zip" {
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        bytes.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(&bytes);
                } else {
                    let body = b"not found";
                    let head = format!(
                        "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes());
                    let _ = stream.write_all(body);
                }
                let _ = stream.flush();
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

/// 建立 zip：`<stem>/<skill>/SKILL.md`（`<name>/SKILL.md` 版面，可被 discover 找到）。
fn make_zip(skill_name: &str, skill_dir: &str, install: Option<&str>) -> Vec<u8> {
    let skill_md = format!(
        "---\nname: {}\ndescription: d276 test skill{}\n---\nD276 body\n",
        skill_name,
        install.map_or(String::new(), |i| format!("\ninstall: {i}"))
    );
    let cursor = std::io::Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(cursor);
    let path = format!("{skill_dir}/SKILL.md");
    zip.start_file(path, zip::write::FileOptions::default())
        .unwrap();
    zip.write_all(skill_md.as_bytes()).unwrap();
    zip.finish().unwrap().into_inner()
}

/// 在 home 內建立一個 zip 檔，回傳 zip 路徑與 stem。
fn make_local_zip(home: &Path) -> (PathBuf, String) {
    let zip_path = home.join("d276-plugin.zip");
    let bytes = make_zip("d276-skill", "d276-plugin", None);
    std::fs::write(&zip_path, &bytes).unwrap();
    (zip_path, "d276-plugin".to_string())
}

/// 以暫存 HOME 跑 `ommd plugin install <target>`，回傳 (exit, stdout, stderr)。
fn run_install(home: &Path, target: &str) -> (i32, String, String) {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    with_mock_env(&mut cmd);
    cmd.env("HOME", home)
        .env("OMMD_DEBUG", "1")
        .current_dir(home)
        .args(["plugin", "install", target]);
    let out = cmd.output().expect("spawn ommd plugin install");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// 讀取 home 的 registry.json。
fn read_registry(home: &Path) -> serde_json::Value {
    serde_json::from_str(
        &std::fs::read_to_string(home.join(".ommd/plugins/registry.json")).unwrap(),
    )
    .unwrap()
}

/// 以暫存 HOME 跑 `ommd -p hello`，觀察自動載入（OMMD_DEBUG=1）。
fn run_print(home: &Path) -> (i32, String, String) {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    with_mock_env(&mut cmd);
    cmd.env("HOME", home)
        .env("OMMD_MODEL", "moda")
        .env("OMMD_DEBUG", "1")
        .env("OMMD_MEMORY_DIR", home.join("memory"))
        .current_dir(home)
        .args(["-p", "hello"]);
    let out = cmd.output().expect("spawn ommd");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// 外掛根目錄：`~/.ommd/plugins`。
fn plugins_root(home: &Path) -> PathBuf {
    home.join(".ommd/plugins")
}

#[test]
fn d276_url_install_records_managed_path() {
    let home = tempfile::Builder::new().prefix("ommd-d276-url-").tempdir().unwrap();
    let zip_bytes = make_zip("d276-skill", "d276-plugin", None);
    let base = start_zip_server(zip_bytes);
    let url = format!("{base}/plugin.zip");

    let (code, stdout, stderr) = run_install(home.path(), &url);
    assert_eq!(code, 0, "install 成功應 exit 0\\nstdout:{stdout}\\nstderr:{stderr}");
    assert!(
        stdout.contains("已安裝並啟用"),
        "stdout 應含已安裝訊息:{stdout}"
    );

    let reg = read_registry(home.path());
    let plugins = reg["plugins"].as_array().expect("registry plugins 陣列");
    assert_eq!(plugins.len(), 1, "registry 應只有一筆: {reg}");
    let entry = &plugins[0];
    let host = "127.0.0.1";
    let expected_path = format!(
        "{}/url/{}/d276-plugin",
        plugins_root(home.path()).display(),
        host
    );
    assert_eq!(
        entry["path"].as_str().unwrap(),
        expected_path,
        "path 應指向受管理安裝目錄: {reg}"
    );
    assert!(entry["enabled"].as_bool().unwrap_or(false));
}

#[test]
fn d276_local_install_records_managed_path_and_survives_zip_removal() {
    let home = tempfile::Builder::new().prefix("ommd-d276-local-").tempdir().unwrap();
    let (zip_path, stem) = make_local_zip(home.path());

    let (code, stdout, stderr) = run_install(home.path(), zip_path.to_str().unwrap());
    assert_eq!(code, 0, "install 成功應 exit 0\\nstdout:{stdout}\\nstderr:{stderr}");
    assert!(stdout.contains("已安裝並啟用"), "stdout:{stdout}");
    assert!(
        !stderr.contains("Warning: 外掛已註冊但載入失敗"),
        "stderr:{stderr}"
    );

    let reg = read_registry(home.path());
    let plugins = reg["plugins"].as_array().expect("registry plugins 陣列");
    assert_eq!(plugins.len(), 1, "registry 應只有一筆: {reg}");
    let entry = &plugins[0];
    let expected_path = format!("{}/local/{stem}", plugins_root(home.path()).display());
    assert_eq!(
        entry["path"].as_str().unwrap(),
        expected_path,
        "path 應指向受管理安裝目錄: {reg}"
    );
    assert!(entry["enabled"].as_bool().unwrap_or(false));

    // 刪除原 zip，不應影響新會話載入。
    std::fs::remove_file(&zip_path).unwrap();
    assert!(!zip_path.exists());

    let (code, _stdout, stderr) = run_print(home.path());
    assert_eq!(code, 0, "新會話應正常: {stderr}");
    assert!(
        stderr.contains("已自動載入"),
        "新會話應自動載入已安裝外掛: {stderr}"
    );
}

#[test]
fn d276_install_command_failed_prints_to_stderr() {
    let home = tempfile::Builder::new().prefix("ommd-d276-cmd-").tempdir().unwrap();
    let (zip_path, _stem) = make_local_zip(home.path());
    // 覆寫為含 install: exit 1 的 zip。
    let bytes = make_zip("d276-skill", "d276-plugin", Some("exit 1"));
    std::fs::write(&zip_path, &bytes).unwrap();

    let (code, _stdout, stderr) = run_install(home.path(), zip_path.to_str().unwrap());
    // D-276 需求 4：install 命令失敗時，失敗命令列在 stderr；結束碼不變。
    assert!(
        stderr.contains("exit 1"),
        "stderr 應列出失敗的 install 命令: {stderr}"
    );
    assert_eq!(code, 0, "install 命令失敗不改變退出碼: {code}");
}

#[test]
fn d276_invalid_zip_fails_without_registry() {
    let home = tempfile::Builder::new().prefix("ommd-d276-bad-").tempdir().unwrap();
    let zip_path = home.join("bad.zip");
    std::fs::write(&zip_path, b"not a zip").unwrap();

    let (code, _stdout, stderr) = run_install(home.path(), zip_path.to_str().unwrap());
    assert_eq!(code, 1, "無效 zip 應 exit 1: {code}");
    assert!(
        stderr.contains("驗證外掛失敗") || stderr.contains("cannot read zip archive"),
        "stderr:{stderr}"
    );

    let reg_path = home.join(".ommd/plugins/registry.json");
    assert!(
        !reg_path.exists() || read_registry(home.path())["plugins"].as_array().unwrap().is_empty(),
        "驗證失敗不應寫入 registry"
    );
}
