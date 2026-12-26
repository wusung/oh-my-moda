use super::{TodoContext, TodoWrite};
use crate::tool::Tool;
use serde_json::json;
use tempfile::TempDir;
use uuid::Uuid;

/// 每個測試獨立的 sessions 目錄與 session id，以參數注入，不 set_var（D-039）。
struct Harness {
    _dir: TempDir,
    tool: TodoWrite,
}

impl Harness {
    fn new() -> Self {
        let dir = TempDir::new().expect("建立臨時目錄");
        let tool = TodoWrite::with_context(TodoContext {
            sessions_dir: dir.path().to_path_buf(),
            session_id: Uuid::new_v4().to_string(),
        });
        Self { _dir: dir, tool }
    }
}

#[tokio::test]
async fn create_then_list_returns_pending_item() {
    let h = Harness::new();
    let tool = &h.tool;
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
    let tool = &h.tool;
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
    let tool = &h.tool;
    let err = tool
        .invoke(json!({ "operation": "mark_complete", "id": "9" }))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("找不到 id 為 9 的待辦事項"));
}

#[tokio::test]
async fn remove_removes_item() {
    let h = Harness::new();
    let tool = &h.tool;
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
async fn empty_session_id_errors() {
    let dir = TempDir::new().expect("建立臨時目錄");
    let tool = TodoWrite::with_context(TodoContext {
        sessions_dir: dir.path().to_path_buf(),
        session_id: String::new(),
    });
    let err = tool.invoke(json!({ "operation": "list" })).await.unwrap_err();
    assert!(err.to_string().contains("OMMD_SESSION_ID"));
}

#[tokio::test]
async fn unknown_operation_errors() {
    let h = Harness::new();
    let tool = &h.tool;
    let err = tool
        .invoke(json!({ "operation": "nope" }))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("不支援的 operation"));
}

#[tokio::test]
async fn create_schema_requires_content() {
    let h = Harness::new();
    let tool = &h.tool;
    let schema = tool.input_schema();
    let required = schema["required"].as_array().expect("required 應為陣列");
    let has_content = required.iter().any(|v| v.as_str() == Some("content"));
    assert!(
        has_content,
        "create 的 content 應列在 input_schema required 中（與 Claude Code TodoWrite 對齊）"
    );
}

#[tokio::test]
async fn create_without_content_returns_error() {
    let h = Harness::new();
    let tool = &h.tool;
    let err = tool
        .invoke(json!({ "operation": "create" }))
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("create 需要 content 參數"),
        "缺 content 時應回明確錯誤，不重複失敗卡住"
    );
}
