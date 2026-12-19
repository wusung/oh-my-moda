//! Session ↔ worktree task correspondence (D-027).
//!
//! Fail-closed validation: when a session is reused, its recorded task must
//! match the task derived from the current working directory; otherwise the
//! session is refused.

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn cwd_task() {
        assert_eq!(
            task_from_cwd(Path::new("/x/SA-204-swe-ommd/oh-my-moda")),
            Some("SA-204-swe-ommd".into())
        );
        assert_eq!(task_from_cwd(Path::new("/x/oh-my-moda")), None);
    }

    #[test]
    fn compatible() {
        assert!(task_compatible(&Some("SA-204".into()), &Some("SA-204".into())));
        assert!(task_compatible(&None, &None));
        assert!(task_compatible(&None, &Some("SA-204".into())));
        assert!(!task_compatible(&Some("SA-204".into()), &Some("SA-205".into())));
        assert!(!task_compatible(&Some("SA-204".into()), &None));
    }

    #[test]
    fn validate() {
        assert!(validate_task_correspondence(&Some("SA-204".into()), &Some("SA-205".into())).is_err());
        assert!(validate_task_correspondence(&Some("SA-204".into()), &Some("SA-204".into())).is_ok());
    }
}
