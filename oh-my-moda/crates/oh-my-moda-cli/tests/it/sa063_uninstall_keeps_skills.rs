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
    // 本機路徑安裝以目錄名稱登記。
    let source = env.path("demo");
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

fn registry(env: &Env) -> String {
    std::fs::read_to_string(env.path("home/.ommd/plugins/registry.json")).unwrap_or_default()
}

/// 舊版接受過的名稱 `..`、`.`：解除註冊時使用者的檔案逐位元組不變。
#[test]
fn old_dot_names_are_unregistered_without_touching_user_files() {
    for (name, flags) in [("..", &[][..]), ("..", &["--purge"]), (".", &[]), (".", &["--purge"])] {
        let env = Env::new();
        let entry = serde_json::json!({"name": name, "version": "", "enabled": true, "source": "x", "installed_at": "0"});
        std::fs::create_dir_all(env.path("home/.ommd/plugins")).unwrap();
        env.put("home/.ommd/plugins/registry.json", &serde_json::json!({"plugins": [entry]}));
        let (settings, skill) = (env.path("home/.claude/settings.json"), env.path("home/.claude/skills/own/SKILL.md"));
        std::fs::create_dir_all(skill.parent().unwrap()).unwrap();
        std::fs::write(&settings, "{\n  \"model\": \"mine\"\n}\n").unwrap();
        std::fs::write(&skill, "MY-SKILL").unwrap();
        let before = [&settings, &skill].map(|path| std::fs::read(path).unwrap());

        let out = plugin(&env, &[&["uninstall", name], flags].concat());

        let after = [&settings, &skill].map(|path| std::fs::read(path).ok());
        assert_eq!(after, before.map(Some), "{name} {flags:?}：{out}");
        assert!(!out.contains(KEPT), "{out}");
        let left: serde_json::Value = serde_json::from_str(&registry(&env)).unwrap();
        assert_eq!(left["plugins"], serde_json::json!([]), "{name} {flags:?}");
    }
}

/// 安裝端拒絕不能當名稱的寫法，紀錄不變；對照：`demo@x` 成功。
#[test]
fn install_rejects_names_that_are_paths() {
    let env = Env::new();
    for spec in ["..@x", ".@x", "a\\b@x"] {
        let before = registry(&env);
        let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", spec]).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{spec}：{stderr}");
        assert!(stderr.contains("PLG_INSTALL_NAME"), "{spec}：{stderr}");
        assert_eq!(registry(&env), before, "{spec}");
    }
    // 含 `/` 的寫法先由 git 位址解析擋下。
    let before = registry(&env);
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").args(["plugin", "install", "a/b@x"]).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("無法解析 git 位址"), "{stderr}");
    assert_eq!(registry(&env), before);
    plugin(&env, &["install", "demo@x"]);
    assert!(registry(&env).contains("\"demo\""));
}

/// 在 `dir` 內執行 `ommd plugin …`；回傳（結束碼，stderr）。
fn run_in(env: &Env, dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let out = env.command().env("OMMD_TRUST_WORKSPACE", "1").current_dir(dir).arg("plugin").args(args).output().unwrap();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// 在外掛目錄內 `install .` 以目錄名稱登記，之後同樣用 `.` 指稱；對照：別的目錄找不到。
#[test]
fn the_current_directory_names_the_installed_plugin() {
    let env = Env::new();
    let source = env.path("here-plugin");
    std::fs::create_dir_all(source.join(".claude-plugin")).unwrap();
    std::fs::create_dir_all(source.join("skills/s")).unwrap();
    let files = [source.join(".claude-plugin/plugin.json"), source.join("skills/s/SKILL.md")];
    std::fs::write(&files[0], r#"{"name":"here-plugin"}"#).unwrap();
    std::fs::write(&files[1], "---\nname: s\ndescription: d\n---\nbody\n").unwrap();
    let before = files.clone().map(|f| std::fs::read(f).unwrap());

    let (code, stderr) = run_in(&env, &source, &["install", "."]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(registry(&env).contains("\"here-plugin\""), "{}", registry(&env));

    let installed = registry(&env);
    let (code, stderr) = run_in(&env, &env.path("work"), &["uninstall", "."]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("PLG_UNINSTALL_NOT_FOUND"), "{stderr}");
    assert_eq!(registry(&env), installed);

    for command in ["disable", "enable", "uninstall"] {
        let (code, stderr) = run_in(&env, &source, &[command, "."]);
        assert_eq!(code, Some(0), "{command}：{stderr}");
    }
    assert!(!registry(&env).contains("here-plugin"), "{}", registry(&env));
    assert_eq!(files.map(|f| std::fs::read(f).ok()), before.map(Some), "外掛目錄內容不變");
}

/// 本機路徑寫法但不存在：指出路徑不存在，紀錄不變。
#[test]
fn a_missing_local_path_is_reported_as_missing() {
    let env = Env::new();
    for spec in ["./nope", "../nope", "/nonexistent/nope"] {
        let (code, stderr) = run_in(&env, &env.path("work"), &["install", spec]);
        assert_eq!(code, Some(2), "{spec}：{stderr}");
        assert!(stderr.contains("本機路徑不存在") && stderr.contains(spec), "{spec}：{stderr}");
        assert!(registry(&env).is_empty(), "{spec}");
    }
}
