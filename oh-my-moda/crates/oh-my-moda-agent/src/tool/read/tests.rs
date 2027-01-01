use super::super::ReadTool;
use crate::tool::Tool;
use serde_json::json;
use std::fs;
use tempfile::TempDir;

/// 短檔回傳原文；超過 256 KB 的整檔讀取必須報錯，不得整個載入記憶體並回傳內容。
#[tokio::test]
async fn long_read_is_still_saved() {
    let dir = TempDir::new().unwrap();
    let short = dir.path().join("short.txt");
    fs::write(&short, "hello world").unwrap();

    let tool = ReadTool::new();
    let result = tool.invoke(json!({ "path": short.to_str().unwrap() })).await.unwrap();
    assert_eq!(result["content"], "1\thello world");

    let long = dir.path().join("long.txt");
    let mut content = String::new();
    for _ in 0..300_000 {
        content.push('x');
    }
    fs::write(&long, &content).unwrap();

    let err = tool.invoke(json!({ "path": long.to_str().unwrap() })).await.unwrap_err();
    assert!(
        err.to_string().contains("256 KB"),
        "over-long read must be rejected, got: {err}"
    );
}
