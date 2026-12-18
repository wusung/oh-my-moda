//! Session ↔ worktree task correspondence (D-027).
//!
//! Fail-closed validation: when a session is reused, its recorded task must
//! match the task derived from the current working directory; otherwise the
//! session is refused.

use std::path::Path;

/// 從工作目錄路徑推導 task：工作樹目錄名（如 `SA-078-swe-ommd`）；
/// 取不到檔名（非工作樹）時回傳 None。
pub fn task_from_cwd(cwd: &Path) -> Option<String> {
    cwd.file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .map(|n| n.to_string())
}

/// fail-closed 對應驗證：session task 與 cwd task 必須相符，否則拒絕跨任務復用。
///
/// 規則：
/// - 兩者皆 None：相符（舊記錄皆無 task 資訊，維持舊行為）。
/// - 兩者皆 Some：相當時相符，否則不相符（跨任務，拒絕復用）。
/// - session None、cwd Some：session 任務未知，不阻擋，由 cwd/name 隔離保護。
/// - session Some、cwd None：session 有明確任務但目前非工作樹，不相符（拒絕）。
///
/// 僅 `session Some、cwd Some 且不相等` 會回傳 `false`；其餘皆視為可復用，
/// 避免將舊格式記錄（task = None）誤判為跨任務而拒絕正常復用。
pub fn task_compatible(session_task: &Option<String>, cwd_task: &Option<String>) -> bool {
    match (session_task, cwd_task) {
        (None, None) => true,
        (Some(a), Some(b)) => a == b,
        (None, Some(_)) => true,
        (Some(_), None) => false,
    }
}

/// session task 與 cwd task 不同則回傳錯誤（fail-closed，拒絕跨任務復用）。
pub fn validate_task_correspondence(
    session_task: &Option<String>,
    cwd_task: &Option<String>,
) -> Result<(), String> {
    if task_compatible(session_task, cwd_task) {
        Ok(())
    } else {
        Err(format!(
            "session task {:?} does not match current worktree task {:?}; \
             refusing cross-task session reuse (fail-closed)",
            session_task, cwd_task
        ))
    }
}
