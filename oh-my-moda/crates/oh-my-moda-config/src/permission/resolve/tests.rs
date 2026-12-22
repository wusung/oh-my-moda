//! D-134：`resolve_path` 單元測試。

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::{resolve_path, MAX_LINKS};

fn base() -> (TempDir, PathBuf) {
    let tmp = tempfile::Builder::new().prefix("ommd-d134-resolve-").tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    std::fs::create_dir_all(base.join("a/b")).unwrap();
    (tmp, base)
}

fn at(path: &str, cwd: &Path) -> Option<PathBuf> {
    resolve_path(Path::new(path), cwd)
}

#[test]
fn plain_and_missing_components() {
    let (_tmp, base) = base();
    assert_eq!(at("a/./b/../x", &base), Some(base.join("a/x")));
    assert_eq!(at("missing/deep/../f", &base), Some(base.join("missing/f")));
    assert_eq!(at("", &base), Some(base.clone()));
    assert_eq!(at("/../..", &base), Some(PathBuf::from("/")));
    std::fs::write(base.join("file"), "").unwrap();
    assert_eq!(at("file/x", &base), Some(base.join("file/x")));
}

#[test]
fn dangling_link_resolves_to_its_target() {
    let (_tmp, base) = base();
    symlink("../gone/new", base.join("a/dl")).unwrap();
    assert_eq!(at("a/dl", &base), Some(base.join("gone/new")));
    assert_eq!(at("a/dl/", &base), Some(base.join("gone/new")));
}

#[test]
fn dotdot_applies_after_link_expansion() {
    let (_tmp, base) = base();
    symlink("a/b", base.join("lnk")).unwrap();
    assert_eq!(at("lnk/../x", &base), Some(base.join("a/x")));
    symlink(base.join("a"), base.join("a/abs")).unwrap();
    assert_eq!(at("a/abs/abs/b", &base), Some(base.join("a/b")));
}

#[test]
fn link_limit_and_loops() {
    let (_tmp, base) = base();
    symlink("loop", base.join("loop")).unwrap();
    assert_eq!(at("loop/x", &base), None);
    symlink("a", base.join("c1")).unwrap();
    for i in 2..=MAX_LINKS + 1 {
        symlink(format!("c{}", i - 1), base.join(format!("c{i}"))).unwrap();
    }
    assert_eq!(at(&format!("c{MAX_LINKS}"), &base), Some(base.join("a")));
    assert_eq!(at(&format!("c{}", MAX_LINKS + 1), &base), None);
}

#[test]
fn overlong_name_is_missing_but_nul_is_unresolvable() {
    let (_tmp, base) = base();
    let long = "x".repeat(300);
    assert_eq!(at(&long, &base), Some(base.join(&long)));
    assert_eq!(at("a\0b", &base), None);
}
