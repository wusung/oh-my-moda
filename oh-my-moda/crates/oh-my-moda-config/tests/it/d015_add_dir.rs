//! SA-015（REQ-015）：`--add-dir` 目錄解析與工作目錄範圍判斷。

use oh_my_moda_config::add_dir::{register, render, resolve_dirs};
use oh_my_moda_config::permission::{classify_tool, ToolClass};
use serde_json::json;
use std::path::PathBuf;

fn tmp(tag: &str) -> tempfile::TempDir {
    tempfile::Builder::new().prefix(tag).tempdir().expect("tempdir")
}

#[test]
fn resolve_handles_relative_duplicate_and_invalid_entries() {
    let cwd = tmp("ommd-d015-cwd-");
    let sub = cwd.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(cwd.path().join("file.txt"), "x").unwrap();
    let raw = ["sub", "missing", "file.txt"].map(PathBuf::from).into_iter().chain([sub.clone()]).collect::<Vec<_>>();

    let (dirs, warnings) = resolve_dirs(&raw, cwd.path());

    assert_eq!(dirs, vec![sub.canonicalize().unwrap()]);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[0].contains("--add-dir: ignoring 'missing'"), "{warnings:?}");
    assert!(warnings[1].contains("--add-dir: ignoring 'file.txt'"), "{warnings:?}");
}

/// 註冊是行程層級的一次性狀態，相關斷言集中在同一個測試。
#[test]
fn registered_dirs_extend_working_directories() {
    let (cwd, a, b, other) = (tmp("ommd-d015-cwd-"), tmp("ommd-d015-a-"), tmp("ommd-d015-b-"), tmp("ommd-d015-o-"));
    std::fs::create_dir(a.path().join("sub")).unwrap();
    assert!(register(&[a.path().into(), b.path().into()]).is_empty());

    let class = |tool: &str, path: PathBuf| classify_tool(tool, &json!({ "path": path }), cwd.path(), None, false);
    assert_eq!(class("read", a.path().join("sub/x.txt")), ToolClass::ReadOnly);
    assert_eq!(class("read", b.path().join("x.txt")), ToolClass::ReadOnly);
    assert!(matches!(class("read", other.path().join("x.txt")), ToolClass::ReadOnlyOutsideWorkingDirs(_)));
    // `..` 逃出 --add-dir 目錄仍屬範圍外。
    let escape = a.path().join("..").join(other.path().file_name().unwrap()).join("x.txt");
    assert!(matches!(class("read", escape), ToolClass::ReadOnlyOutsideWorkingDirs(_)));

    let shown = render();
    for dir in [&a, &b] {
        assert!(shown.contains(dir.path().canonicalize().unwrap().to_str().unwrap()), "{shown}");
    }
}
