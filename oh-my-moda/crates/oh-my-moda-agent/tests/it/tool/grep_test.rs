use oh_my_moda_agent::tool::{GrepTool, Tool};
use serde_json::{json, Value};
use std::fs;
use tempfile::tempdir;

fn seed(dir: &std::path::Path, name: &str, content: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    path
}

fn match_lines(value: &Value) -> Vec<String> {
    value
        .get("matches")
        .and_then(|v| v.as_array())
        .unwrap_or_else(|| panic!("grep 結果缺少 matches 陣列：{value}"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn grep_unclosed_brace_pattern_does_not_parse_error() {
    // 'Ultrareview {' 含未閉合的 '{'，原會觸發
    // 'regex parse error: unclosed counted repetition'，現在應以 literal '{' 命中。
    let dir = tempdir().unwrap();
    seed(dir.path(), "a.txt", "Ultrareview {\nnot this\n");
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    seed(&dir.path().join("sub"), "b.txt", "Ultrareview {5\n");

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({
            "pattern": "Ultrareview {",
            "path": dir.path().to_str().unwrap(),
        }))
        .await;
    assert!(
        result.is_ok(),
        "grep on 'Ultrareview {{' 必須不回傳 regex parse error：{:?}",
        result.err()
    );
    let lines = match_lines(&result.unwrap());
    assert!(
        lines.iter().any(|l| l.contains("Ultrareview {")),
        "應命中含 literal '{{' 的列：{lines:?}",
    );
}

#[tokio::test]
async fn grep_unclosed_brace_on_single_file() {
    let dir = tempdir().unwrap();
    let file = seed(dir.path(), "a.txt", "Ultrareview {\n");

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({ "pattern": "Ultrareview {", "path": file.to_str().unwrap() }))
        .await;
    assert!(result.is_ok(), "{:?}", result.err());
    assert!(!match_lines(&result.unwrap()).is_empty());
}

#[tokio::test]
async fn grep_valid_counted_repetition_still_works() {
    let dir = tempdir().unwrap();
    seed(dir.path(), "a.txt", "aaa\naa\n");

    let tool = GrepTool::new();
    let result = tool
        .invoke(json!({ "pattern": "a{3}", "path": dir.path().to_str().unwrap() }))
        .await;
    assert!(result.is_ok(), "{:?}", result.err());
    let lines = match_lines(&result.unwrap());
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains(":1:"));
}