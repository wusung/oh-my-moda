//! D-267（REQ-063 FR-063-06；AC-063-16、17、19）：`plugin validate` 的欄位值與清單位置；既有外掛不受影響。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;
#[path = "d267_plugin_init/stub.rs"]
mod stub;

use harness::{Run, Sandbox};
use serde_json::{json, Value};
use std::os::unix::fs::symlink;

const PLUGIN: &str = ".claude-plugin/plugin.json";
const SKILL: &str = "---\nname: a\ndescription: d\n---\nbody";
/// 位置警告的文字；檔名本身也含 `.claude-plugin`，所以比對整句。
const MOVE: &str = "Claude Code 不讀這個位置";

/// `proj/p`：一個技能，加上指定的檔案。
fn plugin(files: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.put("proj/p/skills/a/SKILL.md", SKILL);
    for (file, text) in files {
        s.put(&format!("proj/p/{file}"), text);
    }
    s
}

fn validate(s: &Sandbox, path: &str, extra: &[&str]) -> Run {
    s.ommd(&[&["plugin", "validate", path], extra].concat())
}

/// 指定目錄與直接指定檔案各一次；stderr 都含檔名與全部 `fields`。
fn assert_fields(manifest: Value, code: i32, fields: &[&str]) {
    let s = plugin(&[(PLUGIN, &manifest.to_string())]);
    for path in ["./p", "./p/.claude-plugin/plugin.json"] {
        let run = validate(&s, path, &[]).code(code);
        for field in fields {
            let found = run.stderr.lines().any(|l| l.contains("plugin.json'") && l.contains(&format!("{field}：")));
            assert!(found, "{path} {manifest}：缺 {field}\n{}", run.stderr);
        }
        assert!(code != 0 || run.stderr.is_empty(), "{path} {manifest}：{}", run.stderr);
    }
}

#[test]
fn invalid_values_are_errors() {
    assert_fields(json!({"name": "p", "author": "a"}), 1, &["author"]);
    for author in [json!({}), json!({"name": ""}), json!({"name": 5}), json!({"email": "a@b.c"})] {
        assert_fields(json!({"name": "p", "author": author}), 1, &["author.name"]);
    }
    for name in ["my demo", " demo", "a\tb", "a\u{202e}b"] {
        assert_fields(json!({ "name": name }), 1, &["name"]);
    }
    for homepage in ["example.com", "", "http://", "https://a b"] {
        assert_fields(json!({"name": "p", "homepage": homepage}), 1, &["homepage"]);
    }
}

#[test]
fn valid_values_pass_silently() {
    assert_fields(json!({"name": "p"}), 0, &[]);
    for author in [json!({"name": "a"}), json!({"name": "a", "email": "nope", "url": "nope", "zz": 1})] {
        assert_fields(json!({"name": "p", "author": author}), 0, &[]);
    }
    for homepage in ["https://e.invalid/x", "mailto:a@b.c", "file:///x"] {
        assert_fields(json!({"name": "p", "homepage": homepage}), 0, &[]);
    }
    for name in ["外掛", "Demo_X", "a/b", "a.b", "a\u{3000}b"] {
        assert_fields(json!({"name": name, "repository": "nope"}), 0, &[]);
    }
}

#[test]
fn every_error_is_listed() {
    let manifest = json!({"name": "my demo", "author": "a", "homepage": "x"});
    assert_fields(manifest, 1, &["name", "author", "homepage"]);
}

#[test]
fn root_manifest_is_checked_with_a_location_warning() {
    for component in ["SKILL.md", "skills/a/SKILL.md"] {
        let s = Sandbox::new();
        s.put(&format!("proj/p/{component}"), SKILL);
        s.put("proj/p/plugin.json", r#"{"name":"p"}"#);
        let run = validate(&s, "./p", &[]).code(0);
        assert!(run.stderr.contains(MOVE) && run.stderr.contains("./p/plugin.json"), "{component}：{}", run.stderr);
        validate(&s, "./p", &["--strict"]).code(1);
        // 直接指定時不警告位置。
        let run = validate(&s, "./p/plugin.json", &["--strict"]).code(0);
        assert_eq!(run.stderr, "", "{component}");
    }
}

#[test]
fn broken_root_manifest_is_an_error() {
    for (text, needle) in [("{", "line 1"), (r#"{"name":"p","author":"x"}"#, "author：")] {
        let s = plugin(&[("plugin.json", text)]);
        let run = validate(&s, "./p", &[]).code(1);
        let named = run.stderr.lines().any(|l| l.contains("'./p/plugin.json'") && l.contains(needle));
        assert!(named && run.stderr.contains(MOVE), "{text}：{}", run.stderr);
    }
}

#[test]
fn root_manifest_is_ignored_when_the_standard_one_exists() {
    let s = plugin(&[(PLUGIN, r#"{"name":"p"}"#), ("plugin.json", "{")]);
    let run = validate(&s, "./p", &["--strict"]).code(0);
    assert_eq!(run.stderr, "");
}

#[test]
fn dangling_manifest_link_is_an_error() {
    let s = plugin(&[(".claude-plugin/keep", "")]);
    symlink("/nonexistent/plugin.json", s.root.join("proj/p").join(PLUGIN)).unwrap();
    for _ in 0..2 {
        let run = validate(&s, "./p", &[]).code(1);
        assert!(run.stderr.contains(PLUGIN) && !run.stderr.contains(MOVE), "{}", run.stderr);
        s.put("proj/p/plugin.json", r#"{"name":"p"}"#); // 第二次：根目錄另有正確的清單
    }
}

/// 新會話是否自動載入 `name`。
fn assert_loaded(s: &Sandbox, name: &str, case: &str) {
    let (url, _requests) = stub::start();
    let vars = [("OMMD_BASE_URL", url.as_str()), ("NO_PROXY", "127.0.0.1"), ("OMMD_DEBUG", "1")];
    let run = s.ommd_with(&["-p", "go"], &vars).code(0);
    assert!(run.stderr.contains(&format!("已自動載入 '{name}'")), "{case}：{}", run.stderr);
}

/// AC-063-19：`validate` 會拒絕的清單，仍可安裝、列出、停用、啟用與載入。
#[test]
fn tolerated_plugins_still_work() {
    let cases = [
        ("plugin.json", json!({"name": "p", "version": "0.1.0", "description": "d", "author": "Unknown"})),
        (PLUGIN, json!({"name": "p", "author": "x"})),
        (PLUGIN, json!({"name": "my demo"})),
        (PLUGIN, json!({"name": "p", "homepage": "x"})),
    ];
    for (file, manifest) in cases {
        let case = format!("{file} {manifest}");
        let s = plugin(&[(file, &manifest.to_string())]);
        s.ommd(&["plugin", "install", "./p"]).code(0);
        for (command, state) in [("", "[enabled]"), ("disable", "[disabled]"), ("enable", "[enabled]")] {
            if !command.is_empty() {
                s.ommd(&["plugin", command, "p"]).code(0);
            }
            let list = s.ommd(&["plugin", "list"]).code(0).stdout;
            assert!(list.contains("- p ") && list.contains(state), "{case} {command}：{list}");
        }
        assert_loaded(&s, "p", &case);

        // 修改前留下的安裝紀錄（沒有版本）不必重裝。
        let old = json!({"name": "p", "version": "", "enabled": true, "source": "default", "installed_at": "1",
            "path": s.path("proj/p")});
        s.set_registry(json!([old]));
        assert_loaded(&s, "p", &case);
    }
}
