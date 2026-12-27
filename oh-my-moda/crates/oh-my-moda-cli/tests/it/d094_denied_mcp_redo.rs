//! D-094 Redo：`deniedMcpServers` 錯誤訊息路徑與政策變數來源（REQ-115 AC-115-06、AC-115-11）端對端驗收。
//!
//! HOME、專案目錄、managed 檔各自分開；只執行 `ommd mcp list`，server 皆未核准、不碰網路。

use assert_cmd::Command;
use serde_json::{json, Value};
use std::path::Path;

const MANAGED: &str = "managed.json";
const USER_OMMD: &str = "home/.ommd/settings.json";
const USER_CLAUDE: &str = "home/.claude/settings.json";
const PROJECT: &str = "proj/.claude/settings.json";

fn write(root: &Path, rel: &str, value: &Value) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

/// 寫入設定檔後執行 `ommd mcp list`，回傳 (成功, stdout, stderr, 暫存根目錄)。
fn mcp_list(files: &[(&str, Value)], launch_host: Option<&str>) -> (bool, String, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("home")).unwrap();
    write(root, MANAGED, &json!({}));
    let http = |h: &str| json!({"transport": "http", "url": format!("https://{h}/api")});
    let servers = json!({"srv-a": http("a.example.com"), "srv-b": http("b.example.com"), "srv-ok": http("ok.test")});
    write(root, "proj/.mcp.json", &json!({ "mcpServers": servers }));
    for (rel, value) in files {
        write(root, rel, value);
    }
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.current_dir(root.join("proj"))
        .env("HOME", root.join("home"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join(MANAGED))
        .env_remove("MCP_HOST")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMMD_SETTING_SOURCES")
        .args(["mcp", "list"]);
    if let Some(host) = launch_host {
        cmd.env("MCP_HOST", host);
    }
    let out = cmd.output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.success(), text(&out.stdout), text(&out.stderr), dir)
}

/// AC-115-06：四個候選檔各自出錯時，訊息顯示該檔完整路徑與索引；拿掉後正常載入。
#[test]
fn ac115_06_error_shows_the_offending_file() {
    for file in [MANAGED, USER_OMMD, USER_CLAUDE, PROJECT] {
        let (ok, _, err, dir) = mcp_list(&[(file, json!({"deniedMcpServers": ["name:example"]}))], None);
        let path = dir.path().join(file);
        assert!(!ok, "{file} 應報錯");
        assert!(err.contains(&path.display().to_string()), "{file}：{err}");
        assert!(err.contains("deniedMcpServers[0]"), "{file}：{err}");

        let (ok, out, err, _dir) = mcp_list(&[(file, json!({"deniedMcpServers": []}))], None);
        assert!(ok && out.contains("srv-a"), "{file} 對照：{out}{err}");
    }
}

/// AC-115-11 全表：(規則, 設定檔 env, 啟動環境, 隱藏的 server)。
#[test]
fn ac115_11_policy_variable_sources() {
    let (a, b) = ("a.example.com", "b.example.com");
    let plain = "https://${MCP_HOST}/*";
    type Row<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>, &'a [&'a str]);
    let rows: [Row; 8] = [
        ("https://${MCP_HOST:-zz.test}/*", &[(MANAGED, a)], None, &["srv-a"]),
        (plain, &[(MANAGED, a)], Some(b), &["srv-a"]),
        (plain, &[(USER_OMMD, a)], None, &["srv-a"]),
        (plain, &[(USER_CLAUDE, a)], Some(b), &["srv-b"]),
        ("https://${MCP_HOST:-b.example.com}/*", &[(USER_OMMD, a)], None, &["srv-b"]),
        (plain, &[(MANAGED, b), (USER_OMMD, a)], None, &["srv-b"]),
        (plain, &[(PROJECT, a)], None, &[]),
        (plain, &[(USER_CLAUDE, b), (PROJECT, a)], None, &["srv-b"]),
    ];
    for (i, (rule, envs, launch, hidden)) in rows.iter().enumerate() {
        let mut files = vec![(MANAGED, json!({"deniedMcpServers": [{"serverUrl": rule}]}))];
        for (file, host) in *envs {
            if *file == MANAGED {
                files[0].1["env"] = json!({ "MCP_HOST": host });
            } else {
                files.push((file, json!({"env": {"MCP_HOST": host}})));
            }
        }
        let (ok, out, err, _dir) = mcp_list(&files, *launch);
        assert!(ok, "第 {} 列：{err}", i + 1);
        for name in ["srv-a", "srv-b", "srv-ok"] {
            assert_eq!(!out.contains(name), hidden.contains(&name), "第 {} 列 {name}：{out}", i + 1);
        }
    }
}
