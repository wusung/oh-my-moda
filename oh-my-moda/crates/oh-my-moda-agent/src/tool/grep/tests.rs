use super::GrepTool;
use crate::tool::Tool;
use serde_json::{json, Value};
use std::fs;
use tempfile::tempdir;

fn matches_of(value: &Value) -> Vec<String> {
    value
        .get("matches")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn grep_matches_multiple_lines_in_text_file() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, "hello world\nfoo bar\nhello again\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "hello", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
    assert!(matches[0].contains("hello world"));
    assert!(matches[1].contains("hello again"));
}

#[tokio::test]
async fn grep_skips_binary_file_without_error() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("bin.dat");
    // 無效 UTF-8 與 NUL 位元組的二進位檔案
    fs::write(&file, b"\x00\x01\x02\xff\xfe valid text \x00more\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "text", "path": file.to_str().unwrap() });
    // 先前會以 "stream did not contain valid UTF-8" 失敗，現在應回傳空比對且不出錯
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert!(matches.is_empty(), "binary file should be skipped, got {:?}", matches);
}

#[tokio::test]
async fn grep_directory_skips_binary_files_and_searches_text_files() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("text.txt"), "target line\nother line\n").unwrap();
    fs::write(dir.path().join("bin.dat"), b"\x00\x01\xff\xfe\n").unwrap();
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    fs::write(dir.path().join("sub/deep.txt"), "deep target\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "target", "path": dir.path().to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
    assert!(matches.iter().any(|m| m.contains("text.txt") && m.contains("target line")));
    assert!(matches.iter().any(|m| m.contains("sub/deep.txt") && m.contains("deep target")));
}

#[tokio::test]
async fn grep_missing_path_returns_error() {
    let tool = GrepTool::new();
    let args = json!({ "pattern": "x", "path": "/tmp/ommd-grep-nonexistent-path" });
    let result = tool.invoke(args).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn grep_brace_pattern_still_works() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("braces.txt");
    fs::write(&file, "Ultrareview {foo}\nUltrareview {1,2}\nplain line\n").unwrap();

    let tool = GrepTool::new();
    let args = json!({ "pattern": "Ultrareview {", "path": file.to_str().unwrap() });
    let result = tool.invoke(args).await.unwrap();
    let matches = matches_of(&result);

    assert_eq!(matches.len(), 2);
}
