//! `todowrite` 工具：在會話中建立／列出／標記完成／移除待辦事項（REQ-241）。
//!
//! 會話 id 從 `OMMD_SESSION_ID` 環境變數取得（由 CLI 在 `run()` 前設定），
//! 待辦清單寫入會話記錄的 `todos` 欄位（NFR-241-01：會話狀態）。

use crate::cli_session_store::{SessionError, SessionStore};
use crate::tool::Tool;
use crate::todo::{
    load_todos_for_session, save_todos_for_session, TodoItem, TodoList, TodoResult, TodoStatus,
};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::env;
use uuid::Uuid;

const SESSION_ID_ENV: &str = "OMMD_SESSION_ID";

/// `todowrite`：維護目前會話的待辦事項清單。
pub struct TodoWrite;

impl TodoWrite {
    pub fn new() -> Self {
        TodoWrite
    }
}

#[async_trait]
impl Tool for TodoWrite {
    fn name(&self) -> &'static str {
        "todowrite"
    }

    fn description(&self) -> &'static str {
        "Create, list, mark complete, or remove todo items for the current session (REQ-241)."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "enum": ["create", "list", "mark_complete", "remove"],
                    "description": "create：新增待辦；list：列出清單；mark_complete：標記完成；remove：移除"
                },
                "content": {
                    "type": "string",
                    "description": "operation 為 create 時的待辦內容"
                },
                "id": {
                    "type": "string",
                    "description": "operation 為 mark_complete/remove 時的待辦 id"
                },
                "status": {
                    "type": "string",
                    "enum": ["pending", "in_progress", "completed"],
                    "description": "create 時的初始狀態（預設 pending）"
                }
            },
            "required": ["operation"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let session_id = env::var(SESSION_ID_ENV).map_err(|_| {
            anyhow::anyhow!(
                "todowrite: 找不到目前會話，環境變數 {SESSION_ID_ENV} 未設定"
            )
        })?;
        if session_id.trim().is_empty() {
            return Err(anyhow::anyhow!("todowrite: {SESSION_ID_ENV} 為空字串"));
        }
        let session_uid =
            Uuid::parse_str(&session_id).map_err(|e| anyhow::anyhow!("todowrite: 無效的 session id '{session_id}': {e}"))?;
        let store = SessionStore::with_default_dir();
        let mut list = load_todos_for_session(&store, &session_uid)
            .map_err(|e| anyhow::anyhow!("todowrite: 讀取會話待辦失敗：{e}"))?;
        let operation = args
            .get("operation")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow::anyhow!("todowrite: 缺少 operation 參數"))?;
        let result = match operation {
            "create" => {
                let content = args
                    .get("content")
                    .and_then(Value::as_str)
                    .ok_or_else(|| anyhow::anyhow!("todowrite: create 需要 content 參數"))?;
                let status = parse_status(args.get("status").and_then(Value::as_str));
                let id = list.add(content.to_string());
                if status != TodoStatus::Pending {
                    list.set_status(&id, status.clone());
                }
                TodoResult {
                    operation: "create".to_string(),
                    id: Some(id.clone()),
                    content: Some(content.to_string()),
                    status: Some(status),
                    todos: list.items().to_vec(),
                }
            },
            "list" => TodoResult {
                operation: "list".to_string(),
                id: None,
                content: None,
                status: None,
                todos: list.items().to_vec(),
            },
            "mark_complete" => {
                let todo_id = args
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| anyhow::anyhow!("todowrite: mark_complete 需要 id 參數"))?;
                if !list.set_status(todo_id, TodoStatus::Completed) {
                    return Err(anyhow::anyhow!(
                        "todowrite: 找不到 id 為 {todo_id} 的待辦事項"
                    ));
                }
                TodoResult {
                    operation: "mark_complete".to_string(),
                    id: Some(todo_id.to_string()),
                    content: None,
                    status: Some(TodoStatus::Completed),
                    todos: list.items().to_vec(),
                }
            },
            "remove" => {
                let todo_id = args
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| anyhow::anyhow!("todowrite: remove 需要 id 參數"))?;
                if !list.remove(todo_id) {
                    return Err(anyhow::anyhow!(
                        "todowrite: 找不到 id 為 {todo_id} 的待辦事項"
                    ));
                }
                TodoResult {
                    operation: "remove".to_string(),
                    id: Some(todo_id.to_string()),
                    content: None,
                    status: None,
                    todos: list.items().to_vec(),
                }
            },
            other => {
                return Err(anyhow::anyhow!(
                    "todowrite: 不支援的 operation '{other}'（預期 create/list/mark_complete/remove）"
                ))
            }
        };
        save_todos_for_session(&store, &session_uid, &list)
            .map_err(|e| anyhow::anyhow!("todowrite: 寫入會話待辦失敗：{e}"))?;
        Ok(json!(result))
    }

    fn as_any(&self) -> &(dyn Any + 'static) {
        self
    }
}

fn parse_status(value: Option<&str>) -> TodoStatus {
    match value {
        Some("in_progress") => TodoStatus::InProgress,
        Some("completed") => TodoStatus::Completed,
        _ => TodoStatus::Pending,
    }
}

#[cfg(test)]
mod tests;
