use super::*;
use crate::settings::layer_merge::project_allow::{find, Scope};

/// 建立 `dir` 下的 `.claude/settings.local.json`，內容為 `text`。
fn write_local(dir: &Path, text: &str) {
    let path = dir.join(".claude").join(crate::local_rules::FILE_NAME);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn cwd_local_file_at_repo_root_is_not_main_local() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let path = crate::local_rules::settings_path(&root);
    assert!(!is_main_local("local", &path, &root));
}

#[test]
fn main_local_file_seen_from_linked_worktree_is_main_local() {
    let tmp = tempfile::tempdir().unwrap();
    let main = tmp.path().canonicalize().unwrap().join("main");
    let wt = tmp.path().join("wt");
    std::fs::create_dir_all(main.join(".git").join("worktrees").join("wt")).unwrap();
    std::fs::create_dir_all(&wt).unwrap();
    let admin = main.join(".git").join("worktrees").join("wt");
    std::fs::write(admin.join("gitdir"), format!("{}\n", wt.join(".git").display())).unwrap();
    std::fs::write(wt.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
    let wt = wt.canonicalize().unwrap();
    let path = crate::local_rules::settings_path(&wt);
    assert_eq!(path, main.join(".claude").join(crate::local_rules::FILE_NAME));
    assert!(is_main_local("local", &path, &wt));
}

#[test]
fn main_local_file_seen_from_subdirectory_is_main_local() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let sub = root.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let path = crate::local_rules::settings_path(&sub);
    assert!(is_main_local("local", &path, &sub));
}

#[test]
fn cwd_local_allow_at_repo_root_counts_toplevel_allowed_tools() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    write_local(&root, r#"{"allowedTools":["Bash(touch *)"]}"#);
    let found = find(&root, &Scope::default());
    assert!(
        found.iter().any(|a| a.file == Path::new(".claude/settings.local.json") && a.count == 1),
        "頂層 allowedTools 應計入：{found:?}",
    );
}
