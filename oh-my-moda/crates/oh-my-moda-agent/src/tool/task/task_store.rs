//! Task 持久化：`~/.ommd/tasks/<name>/<id>.json`（schema_version、tmp＋rename、fc4 鎖）。
//!
//! 所有路徑由呼叫者傳入，測試可傳入 temp dir；工具層再從 `env_list_dir()` 取
//! `~/.ommd/tasks/<name>`（name 由 OMD_TASK_LIST_ID／CLAUDE_CODE_TASK_LIST_ID 指定，
//! 未設則 "default"；REQ-195-07 裁決：共享清單 ~/.ommd/tasks/<name>/）。

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

#[cfg(unix)]
use std::os::unix::io::AsRawFd;

const SCHEMA_VERSION: u64 = 1;
const LOCK_FILE: &str = ".task-lock";

/// 共享清單根目錄：`~/.ommd/tasks`。
pub fn tasks_root() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|h| h.join(".ommd").join("tasks"))
        .ok_or_else(|| "找不到家目錄".to_string())
}

/// 具名清單目錄。
pub fn list_dir(name: &str) -> PathBuf {
    tasks_root().unwrap_or_else(|_| PathBuf::from(".ommd/tasks")).join(name)
}

/// 讀取環境變數決定的清單名稱（OMD_TASK_LIST_ID 優先，後 CLAUDE_CODE_TASK_LIST_ID，否則 "default"）。
pub fn env_list_name() -> String {
    std::env::var("OMD_TASK_LIST_ID")
        .or_else(|_| std::env::var("CLAUDE_CODE_TASK_LIST_ID"))
        .unwrap_or_else(|_| "default".to_string())
}

/// 確保環境變數指定的清單目錄存在並回傳其路徑。
/// 名稱先經 safe_name 驗證，拒絕 OMD_TASK_LIST_ID／CLAUDE_CODE_TASK_LIST_ID 含 `../` 的路徑遍歷。
pub fn env_list_dir() -> Result<PathBuf, String> {
    let name = safe_name(&env_list_name())?;
    ensure_dir(&name)
}

/// 確保清單目錄存在。
pub fn ensure_dir(name: &str) -> Result<PathBuf, String> {
    let dir = list_dir(name);
    fs::create_dir_all(&dir).map_err(|e| format!("建立任務目錄失敗：{e}"))?;
    Ok(dir)
}

/// 檔名安全性：只接受 `[A-Za-z0-9._-]`，拒絕 `.`、`..` 與路徑分隔（REQ-195 裁決）。
pub fn safe_name(name: &str) -> Result<String, String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err("不允許的清單名稱".to_string());
    }
    if name.contains('/') || name.contains('\\') || name.contains('\0') {
        return Err("清單名稱不得含路徑分隔".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return Err("清單名稱只能使用英數字、點、底線、連字號".to_string());
    }
    Ok(name.to_string())
}

fn task_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 對清單目錄取排他鎖（阻塞），執行 f；跨行程互斥（NFR-195-02）。
/// Unix 用 flock；其餘平台（含 Windows）以 create_new 自旋等待，避免 Unix 專屬呼叫。
fn with_lock<T, F>(dir: &Path, f: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String>,
{
    fs::create_dir_all(dir).map_err(|e| format!("建立目錄失敗：{e}"))?;
    let lock_path = dir.join(LOCK_FILE);
    #[cfg(unix)]
    {
        let file = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .open(&lock_path)
            .map_err(|e| format!("開啟鎖檔失敗：{e}"))?;
        let result = if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
            Err(format!("鎖定失敗：{}", std::io::Error::last_os_error()))
        } else {
            f()
        };
        let _ = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
        result
    }
    #[cfg(not(unix))]
    {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            match fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&lock_path)
            {
                Ok(_file) => {
                    let result = f();
                    let _ = fs::remove_file(&lock_path);
                    return result;
                }
                Err(_) if Instant::now() >= deadline => return Err("鎖定逾時".to_string()),
                Err(_) => thread::sleep(Duration::from_millis(50)),
            }
        }
    }
}

/// 目前的最大數字 id + 1（需在鎖下呼叫）；id 單調遞增且不重複（NFR-195-03）。
fn next_id(dir: &Path) -> Result<String, String> {
    let mut max: u64 = 0;
    if dir.exists() {
        for entry in fs::read_dir(dir).map_err(|e| format!("列目錄失敗：{e}"))? {
            let entry = entry.map_err(|e| format!("讀取項目失敗：{e}"))?;
            let path = entry.path();
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if let Ok(n) = stem.parse::<u64>() {
                    max = max.max(n);
                }
            }
        }
    }
    Ok((max + 1).to_string())
}

/// task 狀態（REQ-195-01：pending→in_progress→completed→deleted）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "deleted")]
    Deleted,
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Pending
    }
}

/// task 持久化檔。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFile {
    pub schema_version: u64,
    pub id: String,
    pub subject: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "activeForm")]
    pub active_form: Option<String>,
    pub status: TaskStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

fn serialize(task: &TaskFile) -> Result<String, String> {
    serde_json::to_string_pretty(task).map_err(|e| format!("序列化失敗：{e}"))
}

/// 原子寫入：寫 sibling tmp 檔後 rename，讀者永不見到截斷檔（NFR-195-02）。
fn atomic_write(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, contents).map_err(|e| format!("寫入暫存檔失敗：{e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("重命名失敗：{e}"))?;
    Ok(())
}

/// 建立一筆 task（鎖下：算出下一 id、寫檔；next_id 必須在 with_lock 內呼叫，否則並行建立會讀到同一個 max id，後寫的 rename 會覆蓋前者，違反 NFR-195-03「id 單調遞增且不重複」）。
pub fn create_task(
    dir: &Path,
    subject: String,
    description: Option<String>,
    active_form: Option<String>,
) -> Result<TaskFile, String> {
    let t = now();
    with_lock(dir, || {
        let id = next_id(dir)?;
        let task = TaskFile {
            schema_version: SCHEMA_VERSION,
            id: id.clone(),
            subject,
            description,
            active_form,
            status: TaskStatus::Pending,
            created_at: t,
            updated_at: t,
        };
        atomic_write(&task_path(dir, &id), &serialize(&task)?)?;
        Ok(task)
    })
}

/// 讀取一筆 task（不存在回 None；毀損回 Err）。讀取不加鎖，因為寫入以 tmp＋rename 原子化。
pub fn read_task(dir: &Path, id: &str) -> Result<Option<TaskFile>, String> {
    let path = task_path(dir, id);
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("讀取失敗：{e}"))?;
    serde_json::from_str(&raw)
        .map(Some)
        .map_err(|e| format!("解析失敗：{e}"))
}

/// 更新一筆 task；status=Deleted 時刪除檔案（自清單消失）。找不到回 None。
pub fn update_task(
    dir: &Path,
    id: &str,
    subject: Option<String>,
    description: Option<Option<String>>,
    active_form: Option<Option<String>>,
    status: Option<TaskStatus>,
) -> Result<Option<TaskFile>, String> {
    with_lock(dir, || {
        let path = task_path(dir, id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path).map_err(|e| format!("讀取失敗：{e}"))?;
        let mut task: TaskFile = serde_json::from_str(&raw).map_err(|e| format!("解析失敗：{e}"))?;
        if let Some(s) = subject {
            task.subject = s;
        }
        if let Some(d) = description {
            task.description = d;
        }
        if let Some(a) = active_form {
            task.active_form = a;
        }
        if let Some(st) = status {
            task.status = st;
        }
        task.updated_at = now();
        match task.status {
            TaskStatus::Deleted => {
                let _ = fs::remove_file(&path);
                Ok(Some(task))
            }
            _ => {
                atomic_write(&path, &serialize(&task)?)?;
                Ok(Some(task))
            }
        }
    })
}

/// 列出未刪除的 task（依 id 數字遞增）。
pub fn list_tasks(dir: &Path) -> Result<Vec<TaskFile>, String> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }
    for entry in fs::read_dir(dir).map_err(|e| format!("列目錄失敗：{e}"))? {
        let entry = entry.map_err(|e| format!("讀取項目失敗：{e}"))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let raw = match fs::read_to_string(&path) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let task: TaskFile = match serde_json::from_str(&raw) {
            Ok(t) => t,
            Err(_) => continue,
        };
        if task.status != TaskStatus::Deleted {
            out.push(task);
        }
    }
    out.sort_by(|a, b| {
        a.id
            .parse::<u64>()
            .unwrap_or(0)
            .cmp(&b.id.parse::<u64>().unwrap_or(0))
    });
    Ok(out)
}
