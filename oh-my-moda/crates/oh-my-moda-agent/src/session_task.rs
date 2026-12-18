//! D-026：session 與工作樹（worktree）任務（task）的對應驗證。
//!
//! 工作樹目錄以任務命名（例如 `SA-204-swe-ommd`、`D-026-swe-20261676`）。
//! Session 檔案寫入時記錄當前 `task`；讀取／恢復時驗證 session 的 `task`
//! 與實際工作目錄一致，避免在錯誤的工作樹上復用舊 session
//!（session/task 不匹配）。

use std::path::Path;

/// 從工作目錄路徑推導當前任務 ID。
///
/// 工作樹目錄名以 `<TaskID>-...` 命名（例如 `SA-204-swe-ommd`、`D-026-swe-20261676`）；
/// 從 `cwd` 的路徑元件中找到第一個符合 `^[A-Z]+-[0-9]+` 開頭的元件，回傳該元件全名
/// 作為 `task`；非工作樹目錄回傳 `None`。
pub fn task_from_cwd(cwd: &Path) -> Option<String> {
    cwd.components()
        .filter_map(|component| component.as_os_str().to_str())
        .find(|name| is_task_dir(name))
        .map(|name| name.to_string())
}

/// 路徑元件是否為任務工作樹目錄：一個或多個大寫 ASCII 字母、連字號、一個或多個 ASCII 數字開頭。
/// 例如 `SA-204-swe-ommd`、`D-026-swe-20261676` 為任務目錄；`oh-my-moda`、`SA-` 不是。
fn is_task_dir(name: &str) -> bool {
    let letters = name.chars().take_while(|c| c.is_ascii_uppercase()).count();
    if letters == 0 {
        return false;
    }
    // 所有前導字母皆為 ASCII，以 bytes 切片不會切中多位元組字元。
    let rest = &name.as_bytes()[letters..];
    rest.starts_with(b"-")
        && rest.get(1..)
            .is_some_and(|digits| digits.first().map_or(false, u8::is_ascii_digit))
}

/// `record_task`（session 檔案記錄的 task）與 `current`（目前工作目錄推導的 task）是否相容。
/// 任一方為 `None`（舊資料未記錄 task，或非工作樹目錄無法推導）→ 視為相容；
/// 兩者皆有時須相等。
pub fn task_compatible(record_task: Option<&str>, current: Option<&str>) -> bool {
    match (record_task, current) {
        (None, _) | (_, None) => true,
        (Some(r), Some(c)) => r == c,
    }
}

/// 驗證 session 記錄的 task 與目前工作目錄對應（fail-closed）。
/// - `record_task` 為 `None`（舊資料）→ 不視為衝突。
/// - 無法從 `cwd` 推導目前 task（非工作樹目錄）→ 不視為衝突。
/// - 兩者皆有且不同 → 回傳錯誤訊息，拒絕跨任務復用 session。
pub fn validate_task_correspondence(record_task: Option<&str>, cwd: &Path) -> Result<(), String> {
    let current = task_from_cwd(cwd);
    match (record_task, current.as_deref()) {
        (Some(record), Some(current)) if record != current => Err(format!(
            "session task '{record}' 與目前工作目錄的 task '{current}' 不匹配（{}），拒絕跨任務復用 session",
            cwd.display()
        )),
        _ => Ok(()),
    }
}
