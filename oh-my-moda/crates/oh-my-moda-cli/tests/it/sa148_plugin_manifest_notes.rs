//! SA-148 / REQ-139：`ommd plugin list` 對安裝外掛中格式錯誤的說明性欄位印出 Note。

#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use serde_json::json;
use std::path::Path;

use harness::{Run, Sandbox};

const PLUGIN: &str = ".claude-plugin/plugin.json";

fn put_manifest(s: &Sandbox, dir: &str, manifest: serde_json::Value) {
    s.put(&format!("{dir}/{PLUGIN}"), manifest);
}

fn put_skill(s: &Sandbox, dir: &str) {
    s.put(&format!("{dir}/skills/a/SKILL.md"), "---\nname: a\ndescription: d\n---\nbody");
}

fn install(s: &Sandbox, dir: &str) -> Run {
    s.ommd(&["plugin", "install", &s.path(dir)])
}

fn list_plugins(s: &Sandbox) -> Run {
    s.ommd(&["plugin", "list"])
}

/// `bad` 的 `author` 為數字、`homepage` 不是網址；`good` 全部合法。
#[test]
fn list_names_each_ignored_field_and_its_file() {
    let s = Sandbox::new();
    put_manifest(&s, "proj/bad", json!({"name": "bad", "author": 5, "homepage": "not a url", "version": "1.2.3"}));
    put_skill(&s, "proj/bad");
    put_manifest(&s, "proj/good", json!({"name": "good", "author": {"name": "x"}, "homepage": "https://example.com", "version": "1.0.0"}));
    put_skill(&s, "proj/good");
    install(&s, "proj/bad").code(0);
    install(&s, "proj/good").code(0);
    let list = list_plugins(&s).code(0);
    let stdout = &list.stdout;
    let notes: Vec<&str> = stdout.lines().filter(|l| l.contains("Note: ignored malformed field in")).collect();
    assert_eq!(notes.len(), 2, "{stdout}");
    assert!(notes.iter().any(|l| l.contains("author") && l.contains("plugin.json")), "{stdout}");
    assert!(notes.iter().any(|l| l.contains("homepage") && l.contains("plugin.json")), "{stdout}");
    assert!(stdout.lines().any(|l| l.contains("- bad (v1.2.3)")), "{stdout}");
    let good_idx = stdout.find("- good").expect("good 未出現在清單中");
    assert!(!stdout[good_idx..].contains("Note:"), "{stdout}");
}

/// 安裝後改安裝目錄內的 plugin.json：壞 → 有提示；改回合法 → 沒有提示。
#[test]
fn fixing_the_field_removes_the_note() {
    let s = Sandbox::new();
    put_manifest(&s, "proj/p", json!({"name": "p", "author": {"name": "x"}, "version": "1.0.0"}));
    put_skill(&s, "proj/p");
    install(&s, "proj/p").code(0);
    let clean = list_plugins(&s).code(0);
    assert!(!clean.stdout.contains("Note:"), "{}", clean.stdout);

    put_manifest(&s, "proj/p", json!({"name": "p", "author": 5}));
    let bad = list_plugins(&s).code(0);
    assert!(bad.stdout.contains("Note: ignored malformed field in"), "{}", bad.stdout);
    assert!(bad.stdout.contains("author"), "{}", bad.stdout);

    put_manifest(&s, "proj/p", json!({"name": "p", "author": {"name": "x"}, "version": "1.0.0"}));
    let fixed = list_plugins(&s).code(0);
    assert!(!fixed.stdout.contains("Note:"), "{}", fixed.stdout);
}

/// 壞欄位不影響技能載入。
#[test]
fn skills_still_load_when_a_field_is_ignored() {
    let s = Sandbox::new();
    put_manifest(&s, "proj/p", json!({"name": "p", "author": 5}));
    put_skill(&s, "proj/p");
    install(&s, "proj/p").code(0);
    let details = s.ommd(&["plugin", "details", "p"]).code(0);
    assert!(details.stdout.contains("skill(s)"), "{}", details.stdout);
    assert!(details.stdout.contains("- Name: a"), "{}", details.stdout);
}
