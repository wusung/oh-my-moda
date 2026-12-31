//! SA-063（REQ-063 FR-063-05、AC-063-05）：`plugin uninstall` 不刪除使用者的 `~/.claude/skills/<name>`。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "sa341_hook_type_warnings/harness.rs"]
mod harness;

use harness::Env;
use std::path::{Path, PathBuf};

const KEPT: &str = "沒有刪除";

/// 執行 `ommd plugin …`，須成功；回傳 stdout 與 stderr。
fn plugin(env: &Env, args: &[&str]) -> String {
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").arg("plugin").args(args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}：{text}");
    text
}

/// 從本機路徑安裝外掛 `demo`，並建立它的資料目錄；回傳安裝來源目錄。
fn install(env: &Env) -> PathBuf {
    let source = env.path("demo-src");
    std::fs::create_dir_all(source.join(".claude-plugin")).unwrap();
    std::fs::write(source.join(".claude-plugin/plugin.json"), r#"{"name":"demo"}"#).unwrap();
    std::fs::create_dir_all(source.join("skills/s")).unwrap();
    std::fs::write(source.join("skills/s/SKILL.md"), "---\nname: s\ndescription: d\n---\nbody\n").unwrap();
    plugin(env, &["install", source.to_str().unwrap()]);
    std::fs::create_dir_all(env.path("home/.ommd/plugins/data/demo")).unwrap();
    assert!(plugin(env, &["list"]).contains("demo"), "對照：安裝後列得到");
    source
}

/// 使用者自己的兩個檔案。
fn write_own_files(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), "MY-SKILL").unwrap();
    std::fs::write(dir.join("notes.txt"), "MY-NOTES").unwrap();
}

#[track_caller]
fn assert_own_files(dir: &Path) {
    for (name, text) in [("SKILL.md", "MY-SKILL"), ("notes.txt", "MY-NOTES")] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).ok().as_deref(), Some(text), "{name}");
    }
}

#[test]
fn keeps_the_users_skill_directory_with_and_without_purge() {
    for flags in [&[][..], &["--purge"]] {
        let env = Env::new();
        let source = install(&env);
        let skills = env.path("home/.claude/skills/demo");
        write_own_files(&skills);
        let out = plugin(&env, &[&["uninstall", "demo"], flags].concat());
        assert_own_files(&skills);
        assert!(out.contains("已移除外掛 'demo'") && out.contains(KEPT), "{flags:?}：{out}");
        assert!(!plugin(&env, &["list"]).contains("demo"), "{flags:?}");
        assert!(source.join(".claude-plugin/plugin.json").is_file(), "安裝來源仍在");
        assert!(!env.path("home/.ommd/plugins/data/demo").exists(), "資料目錄應刪除");
    }
}

#[test]
fn keeps_a_linked_skill_directory_and_its_target() {
    let env = Env::new();
    install(&env);
    let (target, link) = (env.path("my-skills"), env.path("home/.claude/skills/demo"));
    write_own_files(&target);
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let out = plugin(&env, &["uninstall", "demo"]);
    assert!(std::fs::symlink_metadata(&link).is_ok_and(|m| m.file_type().is_symlink()), "連結仍在");
    assert_own_files(&target);
    assert!(out.contains(KEPT), "{out}");
}

/// 對照：沒有技能目錄時不提，資料目錄照常刪除。
#[test]
fn says_nothing_about_a_missing_skill_directory() {
    let env = Env::new();
    let source = install(&env);
    let out = plugin(&env, &["uninstall", "demo"]);
    assert!(out.contains("已移除外掛 'demo'") && !out.contains(KEPT), "{out}");
    assert!(!env.path("home/.ommd/plugins/data/demo").exists(), "資料目錄應刪除");
    assert!(source.is_dir(), "安裝來源仍在");
}
