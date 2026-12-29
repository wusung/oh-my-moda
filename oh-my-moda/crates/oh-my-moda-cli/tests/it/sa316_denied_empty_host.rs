//! SA-316 commit 1：`deniedMcpServers` 的 `https://${V}/*` 在 `V` 是空字串時，
//! 擋下該 scheme 的所有主機（AC-115-18）。
//! 變數一律用 `Command::env` 設在 ommd 子行程。
#![cfg(target_os = "linux")]

use assert_cmd::Command;
use serde_json::{json, Value};
use std::path::Path;

const MANAGED: &str = "managed.json";

fn mcp_list(
    root: &Path,
    managed_rule: &Value,
    servers: &[(&str, &str)],
    launch_env: &[(&str, &str)],
) -> (bool, String, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("home")).unwrap();
    std::fs::create_dir_all(root.join("proj")).unwrap();
    std::fs::write(
        root.join(MANAGED),
        json!({"deniedMcpServers": [managed_rule]}).to_string(),
    )
    .unwrap();
    let mcp_servers: serde_json::Map<String, Value> = servers
        .iter()
        .map(|(name, host)| {
            (name.to_string(), json!({"transport": "http", "url": format!("https://{host}/api")}))
        })
        .collect();
    std::fs::write(
        root.join("proj/.mcp.json"),
        json!({"mcpServers": mcp_servers}).to_string(),
    )
    .unwrap();
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.current_dir(root.join("proj"))
        .env("HOME", root.join("home"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join(MANAGED))
        .env_remove("OMMD_SETTINGS_FILE")
        .args(["mcp", "list"]);
    for (k, v) in launch_env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.success(), text(&out.stdout), text(&out.stderr), dir)
}

/// AC-115-18：`V` 為空字串時，`https://${V}/*` 擋下所有 https 主機；http 主機不受影響。
#[test]
fn ac115_18_empty_host_blocks_every_https_host() {
    let servers = [("srv-a", "a.example.com"), ("srv-b", "b.example.com"), ("srv-ok", "ok.test"), ("srv-http", "http.ok.test")];
    let (ok, out, err, _dir) = mcp_list(
        Path::new(""),
        &json!({"serverUrl": "https://${V}/*"}),
        &servers,
        &[("V", "")],
    );
    assert!(ok, "{err}");
    for name in ["srv-a", "srv-b", "srv-ok"] {
        assert!(!out.contains(name), "https 主機 {name} 應被擋：{out}");
    }
    // http 與 https scheme 不同，不被 `https:///*` 擋下。
    assert!(out.contains("srv-http"), "http 主機不應被擋：{out}");
}

/// `V` 未設時，host 為空，不得變成「比對全部」。
#[test]
fn unset_host_blocks_nothing() {
    let servers = [("srv-a", "a.example.com"), ("srv-ok", "ok.test")];
    let (ok, out, err, _dir) = mcp_list(
        Path::new(""),
        &json!({"serverUrl": "https://${V}/*"}),
        &servers,
        &[],
    );
    assert!(ok, "{err}");
    for name in ["srv-a", "srv-ok"] {
        assert!(out.contains(name), "未設 V 時不得擋 {name}：{out}");
    }
}

/// `V` 設為單一主機時，只擋該主機。
#[test]
fn set_host_blocks_only_that_host() {
    let servers = [("srv-a", "a.example.com"), ("srv-ok", "ok.test")];
    let (ok, out, err, _dir) = mcp_list(
        Path::new(""),
        &json!({"serverUrl": "https://${V}/*"}),
        &servers,
        &[("V", "ok.test")],
    );
    assert!(ok, "{err}");
    assert!(!out.contains("srv-ok"), "ok.test 應被擋：{out}");
    assert!(out.contains("srv-a"), "a.example.com 不應被擋：{out}");
}
