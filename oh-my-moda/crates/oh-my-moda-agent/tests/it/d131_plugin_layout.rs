//! D-131：外掛技能目錄的判斷（標準 `skills/`、manifest `skills`、根目錄單一技能、ommd 既有結構）。
//!
//! 安裝／驗證（`discover`）遇到不合法路徑整個失敗；載入會話（`discover_loadable`）只略過該路徑。

use oh_my_moda_agent::plugin::{discover, discover_loadable};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

struct Plugin(TempDir);

impl Plugin {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    /// 外掛根目錄；上層暫存目錄供「外掛之外」的檔案使用。
    fn root(&self) -> std::path::PathBuf {
        let root = self.0.path().join("plug");
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// 在 `<根>/<rel>/SKILL.md` 建立名為 `name` 的技能。
    fn skill(self, rel: &str, name: &str) -> Self {
        write_skill(&self.root().join(rel), name);
        self
    }

    fn manifest(self, skills: serde_json::Value) -> Self {
        let dir = self.root().join(".claude-plugin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("plugin.json"), serde_json::json!({"name": "plug", "skills": skills}).to_string()).unwrap();
        self
    }

    /// 安裝與載入都成功且結果相同時，回傳技能名稱（保留順序）。
    fn names(&self) -> Vec<String> {
        let strict: Vec<String> = discover(&self.root()).unwrap().0.into_iter().map(|s| s.name).collect();
        let loaded = discover_loadable(&self.root()).unwrap();
        assert!(loaded.skipped.is_empty(), "{:?}", loaded.skipped);
        assert_eq!(strict, loaded.skills.into_iter().map(|s| s.name).collect::<Vec<_>>());
        strict
    }

    /// `discover` 的錯誤必須含 `needle`；載入時只略過該項，仍載入 `good`。
    fn rejected(&self, needle: &str) {
        let err = discover(&self.root()).err().expect("install/validate must fail").to_string();
        assert!(err.contains(needle), "{err}");
        let loaded = discover_loadable(&self.root()).unwrap();
        assert_eq!(loaded.skills.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["good"]);
        assert!(loaded.skipped.len() == 1 && loaded.skipped[0].contains(needle), "{:?}", loaded.skipped);
    }
}

fn write_skill(dir: &Path, name: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("SKILL.md"), format!("---\nname: {name}\ndescription: d\n---\nbody")).unwrap();
}

// ---------- 四種結構 ----------

#[test]
fn standard_skills_directory_wins_over_root_and_legacy() {
    let p = Plugin::new().skill("skills/b", "b").skill("skills/a", "a").skill("", "root").skill("legacy", "legacy");
    assert_eq!(p.names(), ["a", "b"]);
}

#[test]
fn manifest_skills_add_to_the_default_directory() {
    let p = Plugin::new().skill("skills/z", "z").skill("extra/a", "a").skill("one", "one");
    let p = p.manifest(serde_json::json!(["./extra/", "./one"]));
    assert_eq!(p.names(), ["z", "a", "one"]);
}

#[test]
fn manifest_skills_accepts_a_string_without_default_directory() {
    let p = Plugin::new().skill("extra/a", "a").skill("", "root").manifest(serde_json::json!("./extra"));
    assert_eq!(p.names(), ["a"]);
}

#[test]
fn root_skill_is_used_without_skills_directory_or_key() {
    assert_eq!(Plugin::new().skill("", "root").skill("legacy", "legacy").names(), ["root"]);
}

#[test]
fn legacy_children_are_the_last_resort() {
    assert_eq!(Plugin::new().skill("b", "b").skill("a", "a").names(), ["a", "b"]);
    assert_eq!(Plugin::new().skill("skills", "named-skills").names(), ["named-skills"]);
}

#[test]
fn manifest_in_plugin_root_is_read_too() {
    let p = Plugin::new().skill("extra/a", "a");
    fs::write(p.root().join("plugin.json"), r#"{"skills":"./extra"}"#).unwrap();
    assert_eq!(p.names(), ["a"]);
}

// ---------- "." 與重複 ----------

#[test]
fn dot_means_the_plugin_root() {
    for dot in [".", "./"] {
        let p = Plugin::new().skill("skills/s", "s").skill("", "root").manifest(serde_json::json!([dot]));
        assert_eq!(p.names(), ["s", "root"]);
        let p = Plugin::new().skill("child", "child").manifest(serde_json::json!(dot));
        assert_eq!(p.names(), ["child"]);
    }
}

#[test]
fn directory_listed_twice_loads_once() {
    let p = Plugin::new().skill("skills/a", "a").skill("extra/b", "b");
    let p = p.manifest(serde_json::json!(["./extra", "./skills", "./extra/", "./extra/b", "./skills/a"]));
    assert_eq!(p.names(), ["a", "b"]);
}

#[test]
fn same_skill_name_in_two_directories_keeps_the_first() {
    let p = Plugin::new().skill("skills/a", "same").skill("extra/b", "same").manifest(serde_json::json!("./extra"));
    let loaded = discover_loadable(&p.root()).unwrap();
    assert_eq!(loaded.skills.len(), 1);
    assert!(loaded.skills[0].dir.ends_with("skills/a"));
    assert!(loaded.skipped[0].contains("same"), "{:?}", loaded.skipped);
}

// ---------- 路徑逃逸 ----------

#[test]
fn parent_and_absolute_paths_are_rejected() {
    let p = Plugin::new().skill("skills/good", "good");
    let outside = p.0.path().join("outside");
    write_skill(&outside.join("evil"), "evil");
    let absolute = outside.to_string_lossy().into_owned();
    let p = p.manifest(serde_json::json!("./../outside"));
    p.rejected("escapes plugin directory: ./../outside");
    let p = p.manifest(serde_json::json!(["../outside"]));
    p.rejected("escapes plugin directory: ../outside");
    let p = p.manifest(serde_json::json!([absolute]));
    p.rejected(&format!("escapes plugin directory: {absolute}"));
}

#[cfg(unix)]
#[test]
fn symlinks_out_of_the_plugin_are_rejected() {
    use std::os::unix::fs::symlink;
    let outside = |p: &Plugin| {
        let dir = p.0.path().join("outside");
        write_skill(&dir.join("evil"), "evil");
        dir
    };
    // manifest 所列目錄
    let p = Plugin::new().skill("skills/good", "good").manifest(serde_json::json!("./link"));
    symlink(outside(&p), p.root().join("link")).unwrap();
    p.rejected("escapes plugin directory: ./link");
    // skills/ 下的技能目錄
    let p = Plugin::new().skill("skills/good", "good");
    symlink(outside(&p).join("evil"), p.root().join("skills/evil")).unwrap();
    p.rejected("escapes plugin directory: skills/evil");
    // SKILL.md 本身
    let p = Plugin::new().skill("skills/good", "good");
    fs::create_dir_all(p.root().join("skills/evil")).unwrap();
    symlink(outside(&p).join("evil/SKILL.md"), p.root().join("skills/evil/SKILL.md")).unwrap();
    p.rejected("escapes plugin directory: skills/evil");
    // skills/ 本身
    let p = Plugin::new().skill("extra/good", "good").manifest(serde_json::json!("./extra"));
    symlink(outside(&p), p.root().join("skills")).unwrap();
    p.rejected("escapes plugin directory: skills");
}

#[cfg(unix)]
#[test]
fn symlinks_inside_the_plugin_are_followed() {
    let p = Plugin::new().skill("shared/a", "a");
    std::os::unix::fs::symlink("shared", p.root().join("skills")).unwrap();
    assert_eq!(p.names(), ["a"]);
}

// ---------- manifest 錯誤 ----------

#[test]
fn wrong_types_and_bad_paths_are_rejected() {
    let cases = [
        (serde_json::json!(5), "must be a string or an array of strings"),
        (serde_json::json!({"a": "./x"}), "must be a string or an array of strings"),
        (serde_json::json!([5]), "must be a string or an array of strings"),
        (serde_json::json!("./missing"), "path not found: ./missing"),
        (serde_json::json!("./file.txt"), "is not a directory: ./file.txt"),
        (serde_json::json!("extra"), "must start with \"./\": extra"),
        (serde_json::json!(""), "must start with \"./\""),
    ];
    for (value, needle) in cases {
        let p = Plugin::new().skill("skills/good", "good").skill("extra/x", "x").manifest(value);
        fs::write(p.root().join("file.txt"), "x").unwrap();
        p.rejected(needle);
    }
}

#[test]
fn one_bad_entry_does_not_hide_the_valid_ones() {
    let p = Plugin::new().skill("extra/good", "good").manifest(serde_json::json!(["./missing", "./extra"]));
    p.rejected("path not found: ./missing");
}

#[test]
fn nothing_loadable_is_an_error_that_explains_why() {
    let p = Plugin::new().skill("legacy", "legacy").manifest(serde_json::json!("./missing"));
    let err = discover_loadable(&p.root()).err().unwrap().to_string();
    assert!(err.contains("path not found: ./missing"), "{err}");

    let empty = Plugin::new();
    for err in [discover(&empty.root()).err().unwrap(), discover_loadable(&empty.root()).err().unwrap()] {
        let err = err.to_string();
        assert!(err.contains("no plugins found") && err.contains("skills/<name>/SKILL.md"), "{err}");
    }
}
