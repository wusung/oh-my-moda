use super::*;
use std::os::unix::fs::symlink;

fn temp() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    (dir, root)
}

#[test]
fn missing_parts_are_appended_to_the_resolved_ancestor() {
    let (_dir, root) = temp();
    fs::create_dir(root.join("real")).unwrap();
    symlink(root.join("real"), root.join("link")).unwrap();
    assert_eq!(resolve(&root.join("link")).unwrap(), root.join("real"));
    assert_eq!(resolve(&root.join("link/a/b")).unwrap(), root.join("real/a/b"));
}

#[test]
fn unresolvable_paths_are_errors() {
    let (_dir, root) = temp();
    symlink(root.join("missing"), root.join("dangling")).unwrap();
    symlink(root.join("loop"), root.join("loop")).unwrap();
    fs::write(root.join("file"), "").unwrap();
    for path in ["dangling", "dangling/a", "loop", "loop/a", "file/a", "missing/../a"] {
        assert!(resolve(&root.join(path)).is_err(), "{path}");
    }
}

#[test]
fn outside_error_lists_the_resolved_location() {
    let (_dir, root) = temp();
    fs::create_dir_all(root.join("proj")).unwrap();
    fs::create_dir_all(root.join("project-2")).unwrap();
    symlink(root.join("project-2"), root.join("proj/link")).unwrap();
    let error = resolve_inside(&root.join("proj/link/new"), &root.join("proj")).unwrap_err().to_string();
    assert!(error.contains(root.join("project-2/new").to_str().unwrap()), "{error}");
}

#[test]
fn control_characters_in_paths_are_visible() {
    assert_eq!(quoted(Path::new("a\x1b[2Jb")), r"'a\x1b[2Jb'");
}
