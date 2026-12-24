//! AC-063-18「名稱與覆寫」：已有 `.claude-plugin/` 時不改動任何檔案；失敗時原內容完整。

use super::{files, init, manifest, snapshot, DEMO};
use crate::harness::Sandbox;
use std::fs::{self, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt};

fn demo(s: &Sandbox, file: &str) -> std::path::PathBuf {
    s.root.join(DEMO).join(file)
}

/// 執行失敗，而且沙盒內沒有任何改動。
fn assert_untouched(s: &Sandbox, args: &[&str], needle: &str) {
    let before = snapshot(s);
    let run = init(s, args).code(1);
    assert!(run.stderr.contains(needle), "{args:?}：{}", run.stderr);
    assert_eq!(snapshot(s), before, "{args:?}");
}

#[test]
fn rerun_changes_nothing_without_force() {
    for (args, dir) in [(&["demo"][..], DEMO), (&["demo", "--directory", "out"], "proj/out/demo")] {
        let s = Sandbox::new();
        init(&s, args).code(0);
        s.put(&format!("{dir}/SKILL.md"), "MINE");
        assert_untouched(&s, args, "--force");

        for flag in ["--force", "-f"] {
            s.put(&format!("{dir}/SKILL.md"), "MINE");
            s.put(&format!("{dir}/.claude-plugin/plugin.json"), "{}");
            s.put(&format!("{dir}/notes.txt"), "keep");
            init(&s, &[args, &[flag]].concat()).code(0);
            assert!(s.read(&format!("{dir}/SKILL.md")).starts_with("---\nname: demo\n"));
            assert_eq!(manifest(&s, dir)["name"], "demo");
            assert_eq!(files(&s, dir), [".claude-plugin/plugin.json", "SKILL.md", "notes.txt"]);
        }
    }
}

/// `.claude-plugin` 只要存在就算，包括空目錄與失效的連結。
#[test]
fn any_existing_manifest_directory_counts() {
    let s = Sandbox::new();
    fs::create_dir_all(demo(&s, ".claude-plugin")).unwrap();
    assert_untouched(&s, &["demo"], "--force");
    fs::remove_dir(demo(&s, ".claude-plugin")).unwrap();
    symlink("/nonexistent/d267", demo(&s, ".claude-plugin")).unwrap();
    assert_untouched(&s, &["demo"], "--force");
    assert_untouched(&s, &["demo", "--force"], "PLG_INIT");
}

#[test]
fn existing_skill_is_kept_without_force() {
    let s = Sandbox::new();
    s.put(&format!("{DEMO}/SKILL.md"), "MINE");
    let run = init(&s, &["demo"]).code(0);
    assert!(run.stdout.contains("保留"), "{}", run.stdout);
    assert_eq!(s.read(&format!("{DEMO}/SKILL.md")), "MINE");
    assert_eq!(manifest(&s, DEMO)["name"], "demo");
}

/// 失效的 `SKILL.md` 連結也算存在：保留連結，不寫到連結目標。
#[test]
fn dangling_skill_link_is_kept() {
    let s = Sandbox::new();
    fs::create_dir_all(s.root.join(DEMO)).unwrap();
    let target = s.root.join("outside.md");
    symlink(&target, demo(&s, "SKILL.md")).unwrap();
    init(&s, &["demo"]).code(0);
    assert_eq!(fs::read_link(demo(&s, "SKILL.md")).unwrap(), target);
    assert!(!target.exists());
}

/// `--force` 取代連結本身，不改連結指向的檔案。
#[test]
fn force_replaces_links_not_their_targets() {
    let s = Sandbox::new();
    s.put("outside.md", "OUTSIDE");
    fs::create_dir_all(s.root.join(DEMO)).unwrap();
    symlink(s.root.join("outside.md"), demo(&s, "SKILL.md")).unwrap();
    init(&s, &["demo", "--force"]).code(0);
    assert_eq!(s.read("outside.md"), "OUTSIDE");
    assert!(demo(&s, "SKILL.md").symlink_metadata().unwrap().is_file());
}

/// 其中一個檔案寫不進去時，另一個也不能先被覆寫。
#[test]
fn failed_force_keeps_both_files() {
    for (blocked, other) in [(".claude-plugin/plugin.json", "SKILL.md"), ("SKILL.md", ".claude-plugin/plugin.json")] {
        let s = Sandbox::new();
        fs::create_dir_all(demo(&s, blocked)).unwrap();
        s.put(&format!("{DEMO}/{other}"), "MINE");
        assert_untouched(&s, &["demo", "--force"], "PLG_INIT");
    }
}

/// 目錄不能寫入：不留下 `.claude-plugin/`，否則下次要加 `--force` 才能繼續。
#[test]
fn unwritable_directory_leaves_nothing_behind() {
    let s = Sandbox::new();
    s.put(&format!("{DEMO}/SKILL.md"), "MINE");
    let dir = s.root.join(DEMO);
    fs::set_permissions(&dir, Permissions::from_mode(0o555)).unwrap();
    if fs::write(dir.join("probe"), "").is_ok() {
        return; // root 不受權限限制
    }
    assert_untouched(&s, &["demo"], "PLG_INIT");
    assert_untouched(&s, &["demo", "--force"], "PLG_INIT");
    fs::set_permissions(&dir, Permissions::from_mode(0o755)).unwrap();
}

/// 目標位置是檔案，不是目錄。
#[test]
fn plugin_path_that_is_a_file_is_an_error() {
    let s = Sandbox::new();
    s.put(DEMO, "MINE");
    assert_untouched(&s, &["demo"], "PLG_INIT");
    assert_untouched(&s, &["demo", "--force"], "PLG_INIT");
}

/// 新檔案的權限與一般建立的檔案相同，不是暫存檔的 0600。
#[test]
fn new_files_have_normal_permissions() {
    let s = Sandbox::new();
    init(&s, &["demo"]).code(0);
    s.put("reference", "");
    let mode = |path: std::path::PathBuf| path.metadata().unwrap().permissions().mode();
    for file in ["SKILL.md", ".claude-plugin/plugin.json"] {
        assert_eq!(mode(demo(&s, file)), mode(s.root.join("reference")), "{file}");
    }
}
