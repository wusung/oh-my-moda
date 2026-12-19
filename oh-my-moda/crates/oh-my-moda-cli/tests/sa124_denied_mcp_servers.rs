//! SA-124：`deniedMcpServers` 名稱型／URL 型語義（REQ-115）端對端驗收。
//!
//! 以暫存 HOME／cwd 執行 `ommd mcp list` 與 `ommd mcp get`；server 皆未核准，
//! 不觸發健康檢查、不碰網路（NFR-115-01）。

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;

const URL: &str = "https://connectors.example.invalid/mcp";

fn setup(managed: &str, project: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let servers = format!(
        r#"{{ "mcpServers": {{
            "example": {{ "transport": "http", "url": "{URL}" }},
            "example2": {{ "transport": "http", "url": "{URL}" }},
            "other": {{ "transport": "http", "url": "https://other.example.invalid/mcp" }}
        }} }}"#
    );
    std::fs::write(dir.path().join(".mcp.json"), servers).unwrap();
    std::fs::write(dir.path().join("managed.json"), managed).unwrap();
    if let Some(p) = project {
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(dir.path().join(".claude/settings.json"), p).unwrap();
    }
    dir
}

fn ommd(dir: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.current_dir(dir)
        .env("HOME", dir)
        .env("OMMD_MANAGED_SETTINGS_FILE", dir.join("managed.json"))
        .env("OMMD_DEBUG", "1")
        .env_remove("OMMD_SETTINGS_FILE")
        .env_remove("OMD_SETTINGS_FILE")
        .env_remove("OMD_MANAGED_SETTINGS_FILE")
        .env_remove("OMMD_SETTING_SOURCES")
        .args(args)
        .assert()
}

/// AC-115-01：名稱型只隱藏同名 server；debug log 標明被政策隱藏。
#[test]
fn ac115_01_name_entry_hides_only_named_server() {
    let dir = setup(r#"{ "deniedMcpServers": [ { "serverName": "example" } ] }"#, None);
    ommd(dir.path(), &["mcp", "list"])
        .success()
        .stdout(predicate::str::contains("example2"))
        .stdout(predicate::str::contains("other"))
        .stdout(predicate::str::is_match(r"(?m)^example\s").unwrap().not())
        .stderr(predicate::str::contains("server 'example' hidden by policy"));
}

/// AC-115-02／AC-115-03：URL 型隱藏該 URL 全部 server；與名稱型並存皆生效。
#[test]
fn ac115_02_03_url_and_name_entries_both_apply() {
    let managed = format!(
        r#"{{ "deniedMcpServers": [ {{ "serverUrl": "{URL}/" }}, {{ "serverName": "other" }} ] }}"#
    );
    let dir = setup(&managed, None);
    ommd(dir.path(), &["mcp", "list"])
        .success()
        .stdout(predicate::str::contains("尚未配置任何 MCP 伺服器"));
}

/// AC-115-05：project 層的空清單不能放寬 managed 層的拒絕。
#[test]
fn ac115_05_project_cannot_override_managed() {
    let dir = setup(
        r#"{ "deniedMcpServers": [ { "serverName": "example" } ] }"#,
        Some(r#"{ "deniedMcpServers": [] }"#),
    );
    ommd(dir.path(), &["mcp", "get", "example"]).failure();
    ommd(dir.path(), &["mcp", "get", "example2"]).success();
}

/// 錯誤形狀：載入時報錯並指出層級與索引。
#[test]
fn malformed_entry_is_reported_with_location() {
    let dir = setup(r#"{ "deniedMcpServers": [ "name:example" ] }"#, None);
    ommd(dir.path(), &["mcp", "list"])
        .failure()
        .stderr(predicate::str::contains("managed settings: deniedMcpServers[0]"));
}
