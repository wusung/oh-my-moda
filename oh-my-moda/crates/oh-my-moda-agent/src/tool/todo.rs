//! `todowrite` 工具：在會話中建立／列出／標記完成／移除待辦事項（REQ-241）。
//!
//! 會話位置由 CLI 載入會話後以 [`TodoWrite::with_context`] 注入（`Agent::bind_session`，D-063）；
//! 未注入時退回讀 `OMMD_SESSION_ID` 環境變數。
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
use std::path::PathBuf;
use uuid::Uuid;

const SESSION_ID_ENV: &str = "OMMD_SESSION_ID";

/// 注入的會話位置：sessions 目錄與 session id（D-039）。
#[derive(Clone, Debug)]
pub struct TodoContext {
    pub sessions_dir: PathBuf,
    pub session_id: String,
}

/// `todowrite`：維護目前會話的待辦事項清單。
///
/// `context` 為 `None` 時於每次呼叫期從環境變數取值（`OMMD_SESSIONS_DIR`／`OMMD_SESSION_ID`）。
pub struct TodoWrite {
    context: Option<TodoContext>,
}

impl TodoWrite {
    pub fn new() -> Self {
        TodoWrite { context: None }
    }

    /// 以注入的 sessions 目錄與 session id 建立，不讀環境變數。
    pub fn with_context(context: TodoContext) -> Self {
        TodoWrite { context: Some(context) }
    }

    /// 目前會話的待辦清單；讀取失敗時回 `None`，不導致壓縮失敗（lead 裁決 6）。
    pub(crate) fn current(&self) -> Option<Vec<TodoItem>> {
        let (store, session_uid) = self.resolve_session().ok()?;
        let list = load_todos_for_session(&store, &session_uid).ok()?;
        Some(list.items().to_vec())
    }

    /// 解析本次呼叫使用的會話儲存區與 session id。
    fn resolve_session(&self) -> anyhow::Result<(SessionStore, Uuid)> {
        let (store, session_id) = match &self.context {
            Some(ctx) => (SessionStore::new(ctx.sessions_dir.clone()), ctx.session_id.clone()),
            None => {
                let id = env::var(SESSION_ID_ENV).map_err(|_| {
                    anyhow::anyhow!("todowrite: 找不到目前會話，環境變數 {SESSION_ID_ENV} 未設定")
                })?;
                (SessionStore::with_default_dir(), id)
            }
        };
        if session_id.trim().is_empty() {
            return Err(anyhow::anyhow!("todowrite: {SESSION_ID_ENV} 為空字串"));
        }
        let session_uid = Uuid::parse_str(&session_id)
            .map_err(|e| anyhow::anyhow!("todowrite: 無效的 session id '{session_id}': {e}"))?;
        Ok((store, session_uid))
    }
}

#[async_trait]
impl Tool for TodoWrite {
    fn name(&self) -> String {
        "todowrite".to_string()
    }

    fn description(&self) -> String {
        "Create, list, mark complete, or remove todo items for the current session. Use it only for complex work with several steps, not for a single step, a simple edit, or a question. Send todo updates in the same response as your next tool calls, and create several items in one response. Always pass operation. For mark_complete and remove, also pass the id returned by create.".to_string()
    }

    /// 僅維護會話待辦，無檔案／外部副作用，Manual 模式免逐次權限詢問（D-095，對標 Claude Code TodoWrite）。
    fn requires_permission(&self) -> bool {
        false
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "enum": ["create", "list", "mark_complete", "remove"],
                    "description": "The operation to perform. Always required."
                },
                "content": {
                    "type": "string",
                    "description": "The todo text. Used by create; for other operations pass an empty string."
                },
                "id": {
                    "type": "string",
                    "description": "The id returned by create. Required for mark_complete and remove."
                },
                "status": {
                    "type": "string",
                    "enum": ["pending", "in_progress", "completed"],
                    "description": "The initial status for create (default pending)."
                }
            },
            "required": ["content", "operation"],
            "additionalProperties": false
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        let (store, session_uid) = self.resolve_session()?;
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
