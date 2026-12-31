//! REQ-241：任務管理（待辦事項，todo）。
//!
//! 待辦事項列表儲存在會話狀態中（`SessionRecord.todos`，NFR-241-01），
//! 不依賴外部服務。`TodoWrite` 工具與 `ommd todo` 子命令共用此模組。

use crate::cli_session_store::{self, SessionError, SessionStore};
use crate::session_task::task_from_cwd;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use uuid::Uuid;

/// 待辦事項狀態（FR-241-01：待辦／進行中／已完成）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
}

impl Default for TodoStatus {
    fn default() -> Self {
        TodoStatus::Pending
    }
}

/// 單一待辦事項。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    /// 順序編號（字串，供 CLI 與工具參數指定）。
    pub id: String,
    /// 待辦內容。
    pub content: String,
    /// 狀態（未給定時預設 Pending）。
    #[serde(default)]
    pub status: TodoStatus,
    /// 建立時間（Unix 秒）。
    #[serde(default)]
    pub created_at: u64,
    /// 完成時間（Unix 秒，狀態為 Completed 時填寫）。
    #[serde(default)]
    pub completed_at: Option<u64>,
}

/// 待辦事項清單（`Vec` 保持插入順序，即為顯示順序）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TodoList {
    pub items: Vec<TodoItem>,
    #[serde(default)]
    next_id: u64,
}

impl TodoList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[TodoItem] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 新增一筆預設為 Pending 的待辦，回傳指派的 id。
    pub fn add(&mut self, content: String) -> String {
        let id = (self.next_id + 1).to_string();
        self.next_id += 1;
        self.items.push(TodoItem {
            id: id.clone(),
            content,
            status: TodoStatus::Pending,
            created_at: now_unix(),
            completed_at: None,
        });
        id
    }

    /// 將指定 id 的待辦改為 `status`；Completed 時記錄完成時間。
    pub fn set_status(&mut self, id: &str, status: TodoStatus) -> bool {
        match self.items.iter_mut().find(|item| item.id == id) {
            Some(item) => {
                let completed = status == TodoStatus::Completed;
                item.status = status;
                item.completed_at = if completed { Some(now_unix()) } else { None };
                true
            }
            None => false,
        }
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let len = self.items.len();
        self.items.retain(|item| item.id != id);
        self.items.len() != len
    }

    /// 從既有項目推算下一個 id（最大數字 id + 1），讀取舊資料時用。
    fn rebase_next_id(&mut self) {
        let mut max = 0u64;
        for item in &self.items {
            if let Ok(n) = item.id.parse::<u64>() {
                max = max.max(n);
            }
        }
        self.next_id = max;
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 讀取指定會話的待辦清單；無會話記錄或無欄位時回傳空清單。
pub fn load_todos_for_session(
    store: &SessionStore,
    id: &Uuid,
) -> Result<TodoList, SessionError> {
    let path = store.record_path(id);
    if !path.exists() {
        return Ok(TodoList::new());
    }
    let raw = fs::read_to_string(&path).map_err(SessionError::Io)?;
    let record: cli_session_store::SessionRecord = serde_json::from_str(&raw).map_err(|e| {
        SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    })?;
    let mut list = record
        .todos
        .map(|items| TodoList {
            items,
            ..Default::default()
        })
        .unwrap_or_default();
    list.rebase_next_id();
    Ok(list)
}

/// 將待辦清單寫回會話記錄（NFR-241-01：會話狀態，非外部服務）。
pub fn save_todos_for_session(
    store: &SessionStore,
    id: &Uuid,
    list: &TodoList,
) -> Result<(), SessionError> {
    let path = store.record_path(id);
    let raw = if path.exists() {
        fs::read_to_string(&path).map_err(SessionError::Io)?
    } else {
        // 尚無會話記錄時（例如直接以工具操作尚未啟動的會話），以最小欄位建立。
        let now = now_unix();
        let cwd = std::env::current_dir()
            .ok()
            .map(|p| p.to_string_lossy().into_owned());
        let task = cwd.as_deref().and_then(|c| task_from_cwd(Path::new(c)));
        serde_json::to_string(&cli_session_store::SessionRecord {
            id: id.to_string(),
            created_unix: now,
            last_used_unix: now,
            runs: 1,
            pr: None,
            name: None,
            cwd,
            task,
            agent: None,
            agent_prompt: None,
            agent_model: None,
            agent_provider: None,
            todos: None,
        })
        .map_err(|e| SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?
    };
    let mut record: cli_session_store::SessionRecord =
        serde_json::from_str(&raw).map_err(|e| {
            SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        })?;
    record.todos = if list.is_empty() {
        None
    } else {
        Some(list.items.clone())
    };
    let serialized = serde_json::to_string_pretty(&record).map_err(|e| {
        SessionError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    })?;
    cli_session_store::atomic_write(&path, &serialized)?;
    Ok(())
}

/// 操作結果摘要（供工具與 CLI 輸出）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoResult {
    pub operation: String,
    pub id: Option<String>,
    pub content: Option<String>,
    pub status: Option<TodoStatus>,
    pub todos: Vec<TodoItem>,
}

#[cfg(test)]
mod tests;
