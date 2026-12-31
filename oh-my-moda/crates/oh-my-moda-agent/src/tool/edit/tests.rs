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
    assert!(
        err.to_string().contains("String to replace not found"),
        "unexpected: {err}"
    );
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
    assert!(
        err.to_string().contains("matches of the string to replace"),
        "unexpected: {err}"
    );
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
async fn same_strings_no_changes_error() {
    let (_dir, path) = write_tmp("same.txt", "hello world");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "hello", "new_string": "hello"}))
        .await
        .expect_err("same strings must error");
    assert!(
        err.to_string().contains("No changes to make: old_string and new_string are exactly the same."),
        "unexpected: {err}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");
}

#[tokio::test]
async fn crlf_and_lf_same_strings_no_changes_error() {
    // 換行正規化後相同，也視為沒有變更（在讀檔前即判斷）。
    let (_dir, path) = write_tmp("same-crlf.txt", "hello world\n");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "a\r\n", "new_string": "a\n"}))
        .await
        .expect_err("crlf/lf same strings must error");
    assert!(
        err.to_string().contains("No changes to make: old_string and new_string are exactly the same."),
        "unexpected: {err}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world\n");
}

#[tokio::test]
async fn different_strings_succeed() {
    let (_dir, path) = write_tmp("diff.txt", "hello world");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "world", "new_string": "there"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello there");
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

#[tokio::test]
async fn replace_all_true_replaces_all_occurrences() {
    let (_dir, path) = write_txt("replace.txt", "foo and foo and foo");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": true}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "bar and bar and bar");
}

#[tokio::test]
async fn replace_all_false_errors_on_multiple_occurrences() {
    let (_dir, path) = write_txt("replace-false.txt", "foo and foo");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar"}))
        .await
        .expect_err("ambiguous without replace_all must error");
    assert!(
        err.to_string().contains("matches of the string to replace"),
        "unexpected: {err}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "foo and foo");
}

#[tokio::test]
async fn replace_all_string_true_and_false() {
    let (_dir, path) = write_txt("replace-str.txt", "foo foo");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": "true"}))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "bar bar");

    let (_dir, path) = write_txt("replace-str-false.txt", "foo foo");
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": "false"}))
        .await
        .expect_err("replace_all false string must still refuse ambiguous");
    assert!(
        err.to_string().contains("matches of the string to replace"),
        "unexpected: {err}"
    );
}

#[tokio::test]
async fn replace_all_invalid_string_is_error() {
    let (_dir, path) = write_txt("replace-bad.txt", "foo foo");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": "yes"}))
        .await
        .expect_err("invalid replace_all must error");
    assert!(
        err.to_string().contains("Invalid 'replace_all' argument: must be true or false"),
        "unexpected: {err}"
    );
}

#[tokio::test]
async fn replace_all_invalid_type_is_error() {
    let (_dir, path) = write_txt("replace-type.txt", "foo foo");
    let tool = EditTool::new();
    let err = tool
        .invoke(json!({"path": path.to_str().unwrap(), "old_string": "foo", "new_string": "bar", "replace_all": 1}))
        .await
        .expect_err("replace_all number must error");
    assert!(
        err.to_string().contains("Invalid 'replace_all' argument: must be true or false"),
        "unexpected: {err}"
    );
}

#[tokio::test]
async fn edit_result_returns_line_counts() {
    let (_dir, path) = write_tmp("lines.txt", "line1\nline2\nline3\n");
    let tool = EditTool::new();
    let out = tool
        .invoke(json!({
            "path": path.to_str().unwrap(),
            "old_string": "line2\n",
            "new_string": "replaced\nline\n",
        }))
        .await
        .unwrap();
    assert_eq!(out["success"], true);
    assert_eq!(out["lines_removed"], 1);
    assert_eq!(out["lines_added"], 2);
}

fn write_txt(name: &str, content: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("ommd-edit-replace-test-")
        .tempdir()
        .expect("create temp dir");
    let path = dir.path().join(name);
    std::fs::write(&path, content).unwrap();
    (dir, path)
}
