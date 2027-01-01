use super::GlobTool;
use crate::tool::{HiddenPaths, Tool};
use crate::tool::test_cwd::lock;
use serde_json::{json, Value};
use std::fs;
use tempfile::tempdir;

fn files_of(value: &Value) -> Vec<String> {
    value
        .get("files")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

/// D-394：不含 `/` 的 glob 模式（`*.txt`）應在任何深度比對檔名，
/// 等同 `**/*.txt`，對標 Claude Code（REQ-250 FR-250-05-05）。
#[tokio::test]
async fn glob_star_txt_matches_any_depth() {
    let _guard = lock();
    let dir = tempdir().unwrap();
    let prev = std::env::current_dir().expect("讀取目前目錄");
    let _ = std::env::set_current_dir(dir.path());

    fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    fs::write(dir.path().join(".hidden.txt"), "h\n").unwrap();
    fs::create_dir_all(dir.path().join("sub/deep")).unwrap();
    fs::write(dir.path().join("sub/b.txt"), "b\n").unwrap();
    fs::write(dir.path().join("sub/deep/c.txt"), "c\n").unwrap();
    fs::write(dir.path().join("e.md"), "e\n").unwrap();

    let tool = GlobTool::new();
    let result = tool
        .invoke(json!({ "pattern": "*.txt" }))
        .await
        .expect("glob 執行不應失敗");
    let files = files_of(&result);

    // *.txt 等同 **/*.txt：頂層與子目錄的符合檔都列出
    assert!(files.iter().any(|f| f == "a.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == ".hidden.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == "sub/b.txt"), "{files:?}");
    assert!(files.iter().any(|f| f == "sub/deep/c.txt"), "{files:?}");
    // 副檔名不符的不列出
    assert!(!files.iter().any(|f| f == "e.md"), "{files:?}");

    let _ = std::env::set_current_dir(&prev);
}

/// 含目錄部分的樣式只比該層（不受 D-394 變遞迴影響）。
#[tokio::test]
async fn glob_sub_star_txt_only_one_layer() {
    let _guard = lock();
    let dir = tempdir().unwrap();
    let prev = std::env::current_dir().expect("讀取目前目錄");
    let _ = std::env::set_current_dir(dir.path());

    fs::write(dir.path().join("a.txt"), "a\n").unwrap();
    fs::create_dir_all(dir.path().join("sub/deep")).unwrap();
    fs::write(dir.path().join("sub/b.txt"), "b\n").unwrap();
    fs::write(dir.path().join("sub/deep/c.txt"), "c\n").unwrap();

    let tool = GlobTool::new();
    let result = tool
        .invoke(json!({ "pattern": "sub/*.txt" }))
        .await
        .expect("glob 執行不應失敗");
    let files = files_of(&result);

    assert!(files.iter().any(|f| f == "sub/b.txt"), "{files:?}");
    assert!(!files.iter().any(|f| f == "sub/deep/c.txt"), "{files:?}");

    let _ = std::env::set_current_dir(&prev);
}
