use super::TodoWrite;
use crate::tool::Tool;
use serde_json::json;
use std::env;
use tempfile::TempDir;
use uuid::Uuid;

struct Harness {
    _dir: TempDir,
    session_id: Uuid,
}

impl Harness {
    fn new() -> Self {
        let dir = TempDir::new().expect("建立臨時目錄");
        let sessions_dir = dir.path().to_path_buf();
        unsafe { env::set_var("OMMD_SESSIONS_DIR", &sessions_dir) };
        let session_id = Uuid::new_v4();
        unsafe { env::set_var("OMMD_SESSION_ID", session_id.to_string()) };
        Self { _dir: dir, session_id }
    }
}

#[tokio::test]
async fn create_then_list_returns_pending_item() {
    let h = Harness::new();
    let tool = TodoWrite::new();
    let res = tool
        .invoke(json!({ "operation": "create", "content": "建立一個檔案" }))
        .await
        .expect("create 應成功");
    assert_eq!(res["operation"], "create");
    assert_eq!(res["id"], "1");
    assert_eq!(res["content"], "建立一個檔案");
    assert_eq!(res["status"], "pending");
    assert_eq!(res["todos"].as_array().unwrap().len(), 1);

    let res = tool.invoke(json!({ "operation": "list" })).await.expect("list 應成功");
    let todos = res["todos"].as_array().unwrap();
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0]["id"], "1");
    assert_eq!(todos[0]["content"], "建立一個檔案");
    assert_eq!(todos[0]["status"], "pending");
}

#[tokio::test]
async fn mark_complete_sets_completed() {
    let h = Harness::new();
    let tool = TodoWrite::new();
    tool.invoke(json!({ "operation": "create", "content": "做某事" }))
        .await
        .expect("create");
    let res = tool
        .invoke(json!({ "operation": "mark_complete", "id": "1" }))
        .await
        .expect("mark_complete 應成功");
    assert_eq!(res["status"], "completed");
    let todos = res["todos"].as_array().unwrap();
    assert_eq!(todos[0]["status"], "completed");
    assert!(todos[0]["completed_at"].is_number());
}

#[tokio::test]
async fn mark_complete_unknown_id_errors() {
    let h = Harness::new();
    let tool = TodoWrite::new();
    let err = tool
        .invoke(json!({ "operation": "mark_complete", "id": "9" }))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("找不到 id 為 9 的待辦事項"));
}

#[tokio::test]
async fn remove_removes_item() {
    let h = Harness::new();
    let tool = TodoWrite::new();
    tool.invoke(json!({ "operation": "create", "content": "待刪除" }))
        .await
        .expect("create");
    tool.invoke(json!({ "operation": "remove", "id": "1" }))
        .await
        .expect("remove 應成功");
    let res = tool.invoke(json!({ "operation": "list" })).await.expect("list");
    assert!(res["todos"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn missing_session_id_env_errors() {
    unsafe { env::set_var("OMMD_SESSION_ID", "") };
    let tool = TodoWrite::new();
    let err = tool.invoke(json!({ "operation": "list" })).await.unwrap_err();
    assert!(err.to_string().contains("OMMD_SESSION_ID"));
}

#[tokio::test]
async fn unknown_operation_errors() {
    let h = Harness::new();
    let tool = TodoWrite::new();
    let err = tool
        .invoke(json!({ "operation": "nope" }))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("不支援的 operation"));
}
