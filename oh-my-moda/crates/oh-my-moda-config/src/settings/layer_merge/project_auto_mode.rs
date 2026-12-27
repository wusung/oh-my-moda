//! D-191（REQ-067 FR-067-07、FR-067-08）：專案層設定檔的 `autoMode` 一律不採用。
//! 移除專案層（`project`／`local`，含 `ommd.json`／`.claude/settings.*`／`.claude/settings.local.json`）
//! 檔案的整個 `autoMode` 鍵，其他鍵不動；每個檔在 debug log 寫一行，不含規則內容。
//! 同一個檔若為使用者層（`guard.is_project_file` 為 `false`）則不處理，避免重複記錄。
use super::project_mode_guard::ProjectModeGuard;
use crate::debug;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 移除專案層檔案的整個 `autoMode`；其他鍵不動。每個檔在 debug log 記一行，不含規則內容。
pub(super) fn strip(guard: &ProjectModeGuard, layer: &str, path: &Path, obj: &mut Map<String, Value>) {
    if obj.contains_key("autoMode") && guard.is_project_file(layer, path) {
        obj.remove("autoMode");
        log_once(path);
    }
}

/// 類別用 `"settings"`。`debug::enabled_for("settings")` 為 `false` 時直接返回，**不得**
/// 記入去重清單（否則偵錯啟用後就不會再寫）。
/// 路徑先以 `std::path::absolute` 轉成絕對路徑，失敗時用原路徑；去重用
/// `static LOGGED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);`，鎖中毒時以 `into_inner`
/// 取回。
fn log_once(path: &Path) {
    if !debug::enabled_for("settings") {
        return;
    }
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut guard = LOGGED.lock().unwrap_or_else(|e| e.into_inner());
    let logged = guard.get_or_insert_with(HashSet::new);
    if logged.insert(abs.clone()) {
        debug::log(
            "settings",
            format!(
                "ignored autoMode in project settings file {}; autoMode is only read from user settings (~/.claude, ~/.ommd), --settings and managed settings",
                abs.display()
            ),
        );
    }
}

static LOGGED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// strip 僅對專案層檔案移除 `autoMode`，其他鍵不動。
    #[test]
    fn strip_removes_auto_mode_only_for_project_file() {
        let guard = ProjectModeGuard::new(&[]);
        let mut obj = Map::new();
        obj.insert("autoMode".to_string(), json!({"allow": ["P"]}));
        obj.insert("permissions".to_string(), json!({"deny": ["WebFetch"]}));
        let path = Path::new("proj/ommd.json");
        strip(&guard, "project", path, &mut obj);
        assert!(!obj.contains_key("autoMode"));
        assert!(obj.contains_key("permissions"));
    }

    /// 使用者層檔案不被 strip 碰到，`autoMode` 保留。
    #[test]
    fn strip_leaves_user_file_untouched() {
        let guard = ProjectModeGuard::new(&[]);
        let mut obj = Map::new();
        obj.insert("autoMode".to_string(), json!({"allow": ["U"]}));
        let path = Path::new("~/.ommd/settings.json");
        strip(&guard, "user", path, &mut obj);
        assert!(obj.contains_key("autoMode"));
    }
}
