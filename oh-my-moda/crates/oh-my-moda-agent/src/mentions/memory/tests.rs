use super::super::access::Access;
use super::super::Places;
use super::{candidates, read};
use oh_my_moda_config::settings::PermissionsSettings;
use std::fs;
use std::path::{Path, PathBuf};

/// 會話目錄（已 canonicalize）與同層的 `outside/` 目錄。
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir_all(root.join("proj/sub/deep")).unwrap();
    fs::create_dir_all(root.join("outside")).unwrap();
    (dir, root)
}

fn load(cwd: &Path, file: &str, permissions: &PermissionsSettings) -> Vec<PathBuf> {
    let places = Places { cwd, home: None };
    let access = Access::new(permissions, &places, None);
    let file = cwd.join(file);
    let cands = candidates(&file, cwd);
    read(&cands, cwd, &access, &|_| false).into_iter().map(|(path, _)| path).collect()
}

#[test]
fn loads_outer_to_inner_agents_then_claude() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    for rel in ["sub/AGENTS.md", "sub/deep/CLAUDE.md"] {
        fs::write(cwd.join(rel), "memo").unwrap();
    }
    let got = load(&cwd, "sub/deep/z.txt", &PermissionsSettings::default());
    assert_eq!(got, [cwd.join("sub/AGENTS.md"), cwd.join("sub/deep/CLAUDE.md")]);
}

#[test]
fn symlink_to_the_same_file_loads_once() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    fs::write(cwd.join("sub/AGENTS.md"), "memo").unwrap();
    std::os::unix::fs::symlink(cwd.join("sub/AGENTS.md"), cwd.join("sub/CLAUDE.md")).unwrap();
    let got = load(&cwd, "sub/z.txt", &PermissionsSettings::default());
    assert_eq!(got, [cwd.join("sub/AGENTS.md")]);
}

#[test]
fn symlink_outside_the_session_is_not_loaded() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    fs::write(root.join("outside/secret"), "outside memo").unwrap();
    std::os::unix::fs::symlink(root.join("outside/secret"), cwd.join("sub/AGENTS.md")).unwrap();
    assert!(load(&cwd, "sub/z.txt", &PermissionsSettings::default()).is_empty());
}

#[test]
fn denied_memory_file_is_not_loaded() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    fs::write(cwd.join("sub/AGENTS.md"), "memo").unwrap();
    let deny = vec![format!("Read(/{}/sub/AGENTS.md)", cwd.display())];
    let permissions = PermissionsSettings { deny, ..Default::default() };
    assert!(load(&cwd, "sub/z.txt", &permissions).is_empty());
}

#[test]
fn fifo_and_oversized_files_are_not_loaded() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    let status = std::process::Command::new("mkfifo").arg(cwd.join("sub/AGENTS.md")).status().unwrap();
    assert!(status.success());
    fs::write(cwd.join("sub/CLAUDE.md"), vec![b'a'; 256 * 1024 + 1]).unwrap();
    assert!(load(&cwd, "sub/z.txt", &PermissionsSettings::default()).is_empty());
}

#[test]
fn files_outside_the_session_have_no_candidates() {
    let (_dir, root) = fixture();
    let cwd = root.join("proj");
    assert!(candidates(&root.join("outside/x.txt"), &cwd).is_empty());
    assert!(candidates(&cwd.join("../outside/x.txt"), &cwd).is_empty());
    assert!(candidates(&cwd.join("a.txt"), &cwd).is_empty());
}
