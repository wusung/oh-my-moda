//! SA-383 / REQ-333 第 0 批（FR-333-01、02；AC-333-01、02）。
//! 外掛含 ommd 尚未載入的元件（MCP、代理、命令）時，安裝時警告一次並列出數量；
//! 只有這些元件的外掛仍可安裝與驗證；完全沒有元件才回報找不到內容。

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;

const MCP_JSON: &str = r#"{"mcpServers":{"db":{"command":"echo"}}}"#;
const WARN_PREFIX: &str = "ommd does not load";

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn skill(root: &Path) {
    write(root, "skills/demo/SKILL.md", "---\nname: demo\ndescription: demo skill\n---\nbody\n");
}

fn validate(root: &Path) -> assert_cmd::assert::Assert {
    Command::cargo_bin("ommd").unwrap().args(["plugin", "validate"]).arg(root).assert()
}

fn install_output(home: &Path, root: &Path) -> std::process::Output {
    Command::cargo_bin("ommd")
        .unwrap()
        .env("HOME", home)
        .args(["plugin", "install"])
        .arg(root)
        .output()
        .unwrap()
}

#[test]
fn ac02_mcp_only_plugin_validates() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), ".mcp.json", MCP_JSON);
    validate(dir.path()).success();
}

#[test]
fn ac02_agents_only_plugin_validates() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "agents/reviewer.md", "---\nname: reviewer\ndescription: r\n---\nbody\n");
    validate(dir.path()).success();
}

#[test]
fn ac02_commands_only_plugin_validates() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "commands/about.md", "about\n");
    validate(dir.path()).success();
}

#[test]
fn ac02_empty_plugin_still_fails_with_no_plugins_found() {
    let dir = tempfile::tempdir().unwrap();
    validate(dir.path()).failure().stderr(predicate::str::contains("no plugins found"));
}

#[test]
fn ac01_install_warns_once_with_component_counts() {
    let plugin = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    skill(plugin.path());
    write(plugin.path(), ".mcp.json", MCP_JSON);
    write(plugin.path(), "agents/reviewer.md", "---\nname: reviewer\ndescription: r\n---\nbody\n");
    write(plugin.path(), "commands/about.md", "about\n");

    let out = install_output(home.path(), plugin.path());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "install failed: {stderr}");
    assert_eq!(stderr.matches(WARN_PREFIX).count(), 1, "stderr: {stderr}");
    for expected in ["MCP servers 1", "agents 1", "commands 1"] {
        assert!(stderr.contains(expected), "missing `{expected}` in stderr: {stderr}");
    }
}

#[test]
fn ac01_output_style_plugin_install_warns_and_installs() {
    let plugin = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    skill(plugin.path());
    write(plugin.path(), "output-styles/terse.md", "---\nname: terse\n---\nbody\n");

    let out = install_output(home.path(), plugin.path());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "install failed: {stderr}");
    assert_eq!(stderr.matches(WARN_PREFIX).count(), 1, "stderr: {stderr}");
    assert!(stderr.contains("output styles 1"), "stderr: {stderr}");
}

#[test]
fn ac01_manifest_output_style_only_plugin_installs_with_warning() {
    let plugin = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    write(plugin.path(), "styles/terse.md", "---\nname: terse\n---\nbody\n");
    write(plugin.path(), ".claude-plugin/plugin.json", r#"{"name":"demo","outputStyles":"./styles/"}"#);

    let out = install_output(home.path(), plugin.path());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "install failed: {stderr}");
    assert_eq!(stderr.matches(WARN_PREFIX).count(), 1, "stderr: {stderr}");
    assert!(stderr.contains("output styles 1"), "stderr: {stderr}");
}

#[test]
fn ac01_skill_only_plugin_install_has_no_component_warning() {
    let plugin = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    skill(plugin.path());

    let out = install_output(home.path(), plugin.path());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "install failed: {stderr}");
    assert!(!stderr.contains(WARN_PREFIX), "unexpected warning: {stderr}");
}
