//! D-264（AC-063-15）：`plugin validate` 指定目錄時也檢查 `.claude-plugin/` 的清單。

use super::harness::{Run, Sandbox};
use std::os::unix::fs::{symlink, PermissionsExt};

const PLUGIN: &str = ".claude-plugin/plugin.json";
const MARKETPLACE: &str = ".claude-plugin/marketplace.json";
const GOOD_MARKETPLACE: &str = r#"{"name":"m","owner":{"name":"o"},"plugins":[]}"#;

/// `proj/p`：有一個正確的技能，加上指定的清單檔。
fn plugin(manifests: &[(&str, &str)]) -> Sandbox {
    let s = Sandbox::new();
    s.put("proj/p/skills/a/SKILL.md", "---\nname: a\ndescription: d\n---\nbody");
    for (file, text) in manifests {
        s.put(&format!("proj/p/{file}"), text);
    }
    s
}

fn validate(s: &Sandbox, path: &str, extra: &[&str]) -> Run {
    s.ommd(&[&["plugin", "validate", path], extra].concat())
}

/// 目錄與直接指定檔案的結束碼相同，stderr 都含全部 `needles`。
fn assert_both(text: &str, code: i32, needles: &[&str], extra: &[&str]) {
    let s = plugin(&[(PLUGIN, text)]);
    for path in ["./p", "./p/.claude-plugin/plugin.json"] {
        let run = validate(&s, path, extra).code(code);
        for needle in needles {
            assert!(run.stderr.contains(needle), "{path} {text}：缺 {needle:?}\n{}", run.stderr);
        }
        assert_eq!(run.stdout.contains('✓'), code == 0, "{path} {text}\n{}", run.stdout);
    }
}

#[test]
fn correct_manifest_passes_without_warnings() {
    let full = r#"{"$schema":"s","name":"p","version":"1.0.0","description":"d","author":{"name":"x"},
        "homepage":"https://a.invalid","repository":"r","license":"MIT","keywords":["k"],"skills":["./skills"],
        "commands":{},"agents":["./a.md"],"hooks":{"Stop":[]},"mcpServers":{},"userConfig":{}}"#;
    for text in [r#"{"name":"p"}"#, full] {
        assert_both(text, 0, &[], &["--strict"]);
    }
}

#[test]
fn syntax_error_reports_file_line_and_column() {
    assert_both("{\n  \"name\": broken\n}", 1, &["plugin.json", "line 2, column 11"], &[]);
}

#[test]
fn wrong_types_report_every_field() {
    assert_both(r#"{"name":"p","hooks":5}"#, 1, &["plugin.json", "hooks"], &[]);
    assert_both(r#"{"name":5,"hooks":5,"keywords":["k",1]}"#, 1, &["name", "hooks", "keywords"], &[]);
    assert_both("[]", 1, &["plugin.json"], &[]);
}

#[test]
fn missing_or_empty_name_is_an_error() {
    for text in ["{}", r#"{"name":" "}"#, r#"{"version":"1.0.0"}"#] {
        assert_both(text, 1, &["plugin.json", "name"], &[]);
    }
}

#[test]
fn unknown_field_only_fails_with_strict() {
    let text = r#"{"name":"p","zzz":1}"#;
    assert_both(text, 0, &["warning", "plugin.json", "zzz"], &[]);
    let s = plugin(&[(PLUGIN, text)]);
    for path in ["./p", "./p/.claude-plugin/plugin.json"] {
        let run = validate(&s, path, &["--strict"]).code(1);
        assert!(run.stderr.contains("zzz") && run.stderr.contains("PLG_VALIDATE_STRICT"), "{}", run.stderr);
    }
}

#[test]
fn components_are_checked_without_a_manifest() {
    let s = plugin(&[]);
    validate(&s, "./p", &[]).code(0);
    s.put("proj/p/skills/b/SKILL.md", "no frontmatter");
    let broken = validate(&s, "./p", &[]);
    s.put(&format!("proj/p/{PLUGIN}"), r#"{"name":"p"}"#);
    assert_eq!(validate(&s, "./p", &[]).code, broken.code, "有沒有清單都要檢查元件");
}

#[test]
fn neither_manifest_nor_components_is_an_error() {
    let s = Sandbox::new();
    s.put("proj/empty/README.md", "x");
    validate(&s, "./empty", &[]).code(1);
    // 有清單就不要求技能。
    s.put(&format!("proj/only/{PLUGIN}"), r#"{"name":"p"}"#);
    s.put(&format!("proj/market/{MARKETPLACE}"), GOOD_MARKETPLACE);
    for dir in ["./only", "./market"] {
        validate(&s, dir, &[]).code(0);
    }
}

#[test]
fn both_manifests_are_checked_in_a_directory() {
    let s = plugin(&[(MARKETPLACE, GOOD_MARKETPLACE), (PLUGIN, "{")]);
    let run = validate(&s, "./p", &[]).code(1);
    assert!(run.stderr.contains("plugin.json") && !run.stderr.contains("marketplace.json"), "{}", run.stderr);
    validate(&s, "./p/.claude-plugin/marketplace.json", &[]).code(0);

    let s = plugin(&[(MARKETPLACE, "{"), (PLUGIN, r#"{"name":"p","hooks":5}"#)]);
    let run = validate(&s, "./p", &[]).code(1);
    assert!(run.stderr.contains("marketplace.json") && run.stderr.contains("hooks"), "列出所有錯誤：{}", run.stderr);

    let s = plugin(&[(MARKETPLACE, "{"), (PLUGIN, r#"{"name":"p"}"#)]);
    validate(&s, "./p", &[]).code(1);
    validate(&s, "./p/.claude-plugin/plugin.json", &[]).code(0);
}

/// 存在但讀不到的清單不得當成沒有。
#[test]
fn unreadable_manifest_is_an_error() {
    let s = plugin(&[]);
    s.put(&format!("proj/p/{PLUGIN}/x"), "");
    let assert_fails = |case: &str| {
        let run = validate(&s, "./p", &[]).code(1);
        assert!(run.stderr.contains("plugin.json"), "{case}：{}", run.stderr);
    };
    assert_fails("是目錄");

    let file = s.root.join("proj/p").join(PLUGIN);
    std::fs::remove_dir_all(&file).unwrap();
    symlink("/nonexistent/plugin.json", &file).unwrap();
    assert_fails("懸空連結");

    std::fs::remove_file(&file).unwrap();
    std::fs::write(&file, r#"{"name":"p"}"#).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_err() {
        assert_fails("沒有權限"); // root 不受權限限制
    }
}

/// `plugin init` 產生的清單必須通過，而且沒有警告（D-267）。
#[test]
fn manifest_from_plugin_init_passes() {
    let s = Sandbox::new();
    s.ommd(&["plugin", "init", "mine", "--directory", ".", "--author", "me"]).code(0);
    for path in ["./mine", "./mine/.claude-plugin/plugin.json"] {
        let run = validate(&s, path, &["--strict"]).code(0);
        assert_eq!(run.stderr, "", "{path}");
    }
}
