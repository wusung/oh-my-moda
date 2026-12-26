//! D-291：`plugin details` 依註冊表條目的 `path`（安裝目錄）讀取外掛，不把安裝來源標籤（`source`，例：`default`）當路徑。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::Sandbox;
use serde_json::{json, Value};

fn entry(name: &str, source: &str, path: Option<&str>) -> Value {
    let mut e = json!({
        "name": name,
        "version": "1.0.0",
        "enabled": true,
        "source": source,
        "installed_at": "2026-12-26T00:00:00Z",
    });
    if let Some(p) = path {
        e["path"] = json!(p);
    }
    e
}

/// 註冊表條目 `source=default`、`path=<絕對路徑>`：details 讀 path、列出元件、退出碼 0。
#[test]
fn details_reads_registry_path_not_source_label() {
    let s = Sandbox::new();
    let dir = s.plugin("demo-src");
    s.set_registry(json!([entry("demo-reg", "default", Some(&dir))]));
    let run = s.ommd(&["plugin", "details", "demo-reg"]).code(0);
    assert!(run.stdout.contains(&format!("  Path: {dir}")), "{}", run.stdout);
    assert!(!run.stdout.contains("Path: default"), "{}", run.stdout);
    assert!(!run.stdout.contains("does not exist"), "{}", run.stdout);
    assert!(run.stdout.contains("Components: 1 skill(s)"), "{}", run.stdout);
    assert!(run.stdout.contains("Name: a"), "{}", run.stdout);
}

/// 本機目錄安裝後，details 以名稱查註冊表，顯示安裝目錄（registry `path`）並列出元件。
#[test]
fn details_after_local_install_shows_install_dir() {
    let s = Sandbox::new();
    // 註冊名稱取自來源目錄名（demo）；來源放在 src/，使 cwd（proj）下沒有同名路徑，details 走註冊表查找。
    s.put("src/demo/.claude-plugin/plugin.json", json!({"name": "demo"}).to_string());
    s.put("src/demo/skills/a/SKILL.md", "---\nname: a\ndescription: d\n---\nbody");
    s.ommd(&["plugin", "install", &s.path("src/demo")]).code(0);
    let reg: Value = serde_json::from_str(&s.registry()).unwrap();
    let installed = reg["plugins"][0]["path"].as_str().unwrap().to_string();
    assert!(installed.starts_with('/'), "{installed}");
    let run = s.ommd(&["plugin", "details", "demo"]).code(0);
    assert!(run.stdout.contains(&format!("  Path: {installed}")), "{}", run.stdout);
    assert!(!run.stdout.contains("Path: default"), "{}", run.stdout);
    assert!(run.stdout.contains("Components: 1 skill(s)"), "{}", run.stdout);
}

/// 註冊表條目無 `path`（managed-redirect）：不把來源標籤當路徑顯示，輸出說明，退出碼 1。
#[test]
fn details_without_registry_path_explains_instead_of_label() {
    let s = Sandbox::new();
    s.set_registry(json!([entry("redir", "managed-redirect:src", None)]));
    let run = s.ommd(&["plugin", "details", "redir"]).code(1);
    assert!(!run.stdout.contains("Path: managed-redirect"), "{}", run.stdout);
    assert!(run.stdout.contains("No install path recorded"), "{}", run.stdout);
}
