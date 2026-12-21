use super::*;
use tempfile::TempDir;

fn write_tmp(name: &str, content: &str) -> (TempDir, std::path::PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("ommd-edit-tool-test-")
        .tempdir()
        .expect("create temp dir");
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    (dir, path)
}

#[tokio::test]
async fn replaces_unique_occurrence() {
    let (_dir, path) = write_tmp("unique.txt", "hello foo world");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "hello bar world"
    );
}

#[tokio::test]
async fn missing_old_string_is_error() {
    let (_dir, path) = write_tmp("missing.txt", "hello world");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "nope-xyz", "new_string": "bar"}))
        .await
        .expect_err("missing old_string must error");
    assert!(err.to_string().contains("String not found"), "unexpected: {err}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");
}

#[tokio::test]
async fn ambiguous_old_string_is_error() {
    let (_dir, path) = write_tmp("dup.txt", "foo and foo");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .expect_err("ambiguous old_string must error");
    assert!(err.to_string().contains("not unique"), "unexpected: {err}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "foo and foo");
}

#[tokio::test]
async fn empty_old_string_is_error() {
    let (_dir, path) = write_tmp("empty.txt", "abc");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "", "new_string": "x"}))
        .await
        .expect_err("empty old_string must error");
    assert!(err.to_string().contains("must not be empty"), "unexpected: {err}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "abc");
}

#[tokio::test]
async fn missing_new_string_is_error() {
    let (_dir, path) = write_tmp("new-missing.txt", "hello world");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "hello"}))
        .await
        .expect_err("missing new_string must error");
    assert!(
        err.to_string().contains("Missing or invalid 'new_string'"),
        "unexpected: {err}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");
}

#[tokio::test]
async fn edits_utf8_with_bom() {
    let (_dir, path) = write_tmp("bom.txt", "hello foo world");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"hello foo world");
    std::fs::write(&path, &bytes).unwrap();
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    let content = std::fs::read_to_string(&path).unwrap();
    assert_eq!(content, "\u{FEFF}hello bar world");
}

#[tokio::test]
async fn edits_crlf_preserves_line_ending() {
    let (_dir, path) = write_tmp("crlf.txt", "hello\r\nfoo\r\nworld");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    let content = std::fs::read_to_string(&path).unwrap();
    assert_eq!(content, "hello\r\nbar\r\nworld");
}

#[tokio::test]
async fn edits_utf8_bom_crlf_preserves_bom_and_line_ending() {
    let (_dir, path) = write_tmp("bomcrlf.txt", "hello\r\nfoo\r\nworld");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"hello\r\nfoo\r\nworld");
    std::fs::write(&path, &bytes).unwrap();
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.starts_with('\u{FEFF}'), "BOM must be preserved");
    assert_eq!(content, "\u{FEFF}hello\r\nbar\r\nworld");
}

#[tokio::test]
async fn edits_crlf_old_string_with_crlf_matches() {
    let (_dir, path) = write_tmp("crlfcopy.txt", "line1\r\nfoo\r\nline3\r\n");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "line1\r\nfoo\r\nline3", "new_string": "line1\r\nbar\r\nline3"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    let content = std::fs::read_to_string(&path).unwrap();
    assert_eq!(content, "line1\r\nbar\r\nline3\r\n");
}
