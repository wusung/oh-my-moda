//! Unit tests for `WriteTool` result line counts (D-090).

use super::*;
use tempfile::TempDir;

fn write_tmp(name: &str, content: &str) -> (TempDir, std::path::PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("ommd-write-tool-test-")
        .tempdir()
        .expect("create temp dir");
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    (dir, path)
}

#[tokio::test]
async fn write_result_returns_line_counts() {
    let (_dir, path) = write_tmp("existing.txt", "old line 1\nold line 2\n");
    let tool = WriteTool::new();
    let out = tool
        .invoke(json!({
            "path": path.to_str().unwrap(),
            "content": "new line 1\nnew line 2\nnew line 3\n",
        }))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(out["lines_removed"], 2);
    assert_eq!(out["lines_added"], 3);
}

#[tokio::test]
async fn write_new_file_returns_zero_removed() {
    let dir = tempfile::Builder::new()
        .prefix("ommd-write-new-test-")
        .tempdir()
        .expect("create temp dir");
    let path = dir.path().join("new.txt");
    let tool = WriteTool::new();
    let out = tool
        .invoke(json!({
            "path": path.to_str().unwrap(),
            "content": "only\ncontent\n",
        }))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(out["lines_removed"], 0);
    assert_eq!(out["lines_added"], 2);
}
