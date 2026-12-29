//! Plan mode gate：plan 模式下擋下寫入類工具，唯讀與免權限工具照常執行。
//!
//! 呼叫時機：`process_tool_call` 取得權限閘門（deny）結果之後、任何詢問之前。
//! 順序：deny → plan → 詢問，避免「問了又不執行」。被 plan 擋下的呼叫不得出現詢問。
//!
//! 擋下時回傳 `(msg, is_error = false)`，並由呼叫端寫入 guard 與 `tool_results`。
//!
//! 這是步驟 1 的共用檢查：plan mode 下所有需要權限的非唯讀工具一律擋下。
//! 步驟 2 會細化哪些工具豁免（本會話計畫檔、唯讀 Bash、MCP readOnlyHint 等）。

use std::path::{Path, PathBuf};

use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::PermissionMode;
use crate::tool::file_access::FileTarget;

use super::tool_permission::is_readonly_tool;

/// plan 模式下是否應擋下此工具。
///
/// 回傳 `Some((msg, false))` 表示擋下，`msg` 為工具結果文字，`is_error` 固定 `false`。
/// 回傳 `None` 表示不擋，交由後續權限流程（詢問/執行/拒絕）。
pub(super) fn plan_gate(
    plan_mode: PermissionMode,
    tool_name: &str,
    requires_permission: bool,
    _target: Option<&FileTarget>,
    _plans_dir: Option<&Path>,
) -> Option<(String, bool)> {
    if plan_mode != PermissionMode::Plan {
        return None;
    }
    if is_readonly_tool(tool_name) {
        return None;
    }
    if !requires_permission {
        return None;
    }
    // plan mode 下需要權限的非唯讀工具一律擋下；不彈出詢問。
    let msg = format!(
        "tool \"{tool_name}\" not executed: plan mode — present the plan via ExitPlanMode for approval"
    );
    Some((msg, false))
}

/// 以 `plansDirectory` 設定解析的絕對目錄（展開 `~`；失敗則回 None）。
pub(super) fn plans_dir_from_setting(setting: &str) -> Option<PathBuf> {
    resolve_plans_dir(setting).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::PermissionMode;

    #[test]
    fn plan_gate_blocks_write_in_plan_mode() {
        let (msg, is_error) = plan_gate(PermissionMode::Plan, "write", true, None, None).unwrap();
        assert!(!is_error);
        assert_eq!(
            msg,
            "tool \"write\" not executed: plan mode — present the plan via ExitPlanMode for approval"
        );
    }

    #[test]
    fn plan_gate_blocks_edit_in_plan_mode() {
        let (msg, is_error) = plan_gate(PermissionMode::Plan, "edit", true, None, None).unwrap();
        assert!(!is_error);
        assert_eq!(
            msg,
            "tool \"edit\" not executed: plan mode — present the plan via ExitPlanMode for approval"
        );
    }

    #[test]
    fn plan_gate_allows_readonly_in_plan_mode() {
        assert!(plan_gate(PermissionMode::Plan, "read", false, None, None).is_none());
    }

    #[test]
    fn plan_gate_allows_plan_control_tools() {
        assert!(plan_gate(PermissionMode::Plan, "enter_plan_mode", false, None, None).is_none());
        assert!(plan_gate(PermissionMode::Plan, "exit_plan_mode", false, None, None).is_none());
    }

    #[test]
    fn plan_gate_allows_non_plan_mode() {
        assert!(plan_gate(PermissionMode::Manual, "write", true, None, None).is_none());
        assert!(plan_gate(PermissionMode::Auto, "write", true, None, None).is_none());
    }

    #[test]
    fn plan_gate_allows_free_tools_in_plan_mode() {
        assert!(plan_gate(PermissionMode::Plan, "todowrite", false, None, None).is_none());
    }
}
