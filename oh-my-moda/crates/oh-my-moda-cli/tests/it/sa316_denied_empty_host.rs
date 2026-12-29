//! SA-316（FR-115-12、AC-115-18）：`deniedMcpServers` 的變數值改變網址範圍時仍照展開結果比對；
//! 主機變數是空字串時，擋下該 scheme 的所有主機。以 `ommd mcp list` 觀察，不連外部網路。
#![cfg(target_os = "linux")]

use serde_json::{json, Map, Value};
use std::process::{Command, Stdio};

const OK: &str = "https://ok.test/api";

/// 規則為 `rule`、啟動環境的 `V` 為 `value` 時，`urls` 中仍列出的伺服器。
fn listed(rule: &str, value: Option<&str>, urls: &[&str]) -> Vec<String> {
    let dir = tempfile::Builder::new().prefix("ommd-sa316-").tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::create_dir_all(root.join("home")).unwrap();
    std::fs::create_dir_all(root.join("proj")).unwrap();
    let servers: Map<String, Value> =
        urls.iter().enumerate().map(|(i, url)| (format!("srv{i}"), json!({"type": "http", "url": url}))).collect();
    std::fs::write(root.join("home/.claude.json"), json!({"mcpServers": servers}).to_string()).unwrap();
    let managed = json!({"deniedMcpServers": [{"serverUrl": rule}]});
    std::fs::write(root.join("managed.json"), managed.to_string()).unwrap();
    let mut cmd = Command::new("timeout");
    cmd.arg("60")
        .arg(env!("CARGO_BIN_EXE_ommd"))
        .args(["mcp", "list"])
        .current_dir(root.join("proj"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", root.join("home"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join("managed.json"))
        // 健康檢查一律經過沒有服務的本機埠，立即失敗
        .env("HTTP_PROXY", "http://127.0.0.1:1")
        .env("HTTPS_PROXY", "http://127.0.0.1:1")
        .stdin(Stdio::null());
    if let Some(value) = value {
        cmd.env("V", value);
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    urls.iter().enumerate().filter(|(i, _)| stdout.contains(&format!("srv{i}"))).map(|(_, url)| url.to_string()).collect()
}

#[test]
fn values_are_matched_after_expansion() {
    for (rule, value, blocked) in [
        ("https://${V}/*", "a.test:8443", "https://a.test:8443/z"),
        ("https://${V}/*", "127.0.0.1:8080", "https://127.0.0.1:8080/z"),
        ("https://${V}/*", "a.test/x", "https://a.test/x/z"),
        ("https://${V}/*", "u@a.test", "https://a.test/z"),
        ("${V}", "https://a.test/mcp", "https://a.test/mcp"),
        ("https://a.test/x/${V}", "../mcp", "https://a.test/mcp"),
    ] {
        assert_eq!(listed(rule, Some(value), &[blocked, OK]), [OK], "{rule} V={value}");
        // 對照：換成不相干的規則時兩個都列出
        assert_eq!(listed("https://other.test/*", Some(value), &[blocked, OK]), [blocked, OK], "對照 {blocked}");
    }
}

/// 空字串與 `*` 擋下所有 https 主機，不影響 http；直接寫成 `https:///*` 也一樣。
#[test]
fn an_empty_host_blocks_every_host_of_the_scheme() {
    let urls = ["https://a.test:8443/z", OK, "http://a.test/api"];
    for (rule, value) in [("https://${V}/*", Some("")), ("https://${V}/*", Some("*")), ("https:///*", None)] {
        assert_eq!(listed(rule, value, &urls), ["http://a.test/api"], "{rule} V={value:?}");
    }
}

/// 未設的變數保留原文，不等於空字串。
#[test]
fn an_unset_host_blocks_nothing() {
    assert_eq!(listed("https://${V}/*", None, &[OK]), [OK]);
}
