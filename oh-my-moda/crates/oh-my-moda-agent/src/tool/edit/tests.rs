use super::*;

fn write_tmp(name: &str, content: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ommd-edit-tool-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

#[tokio::test]
async fn replaces_unique_occurrence() {
    let path = write_tmp("unique.txt", "hello foo world");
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
    let path = write_tmp("missing.txt", "hello world");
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
    let path = write_tmp("dup.txt", "foo and foo");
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
    let path = write_tmp("empty.txt", "abc");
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
    let path = write_tmp("new-missing.txt", "hello world");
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
