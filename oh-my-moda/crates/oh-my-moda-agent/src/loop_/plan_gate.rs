//! Plan mode gate：plan 模式下擋下寫入類工具，唯讀與 plan 控制工具照常執行。
//!
//! 呼叫時機：`process_tool_call` 取得權限閘門（deny）結果之後、任何詢問之前。
//! 順序：deny → plan → 詢問，避免「問了又不執行」。被 plan 擋下的呼叫不得出現詢問。
//!
//! 擋下時回傳 `(msg, is_error = true)`，並由呼叫端寫入 guard 與 `tool_results`。
//!
//! 計畫檔例外（FR-203-06）：`target` 落在 `plans_dir` 內的檔案可寫，其餘寫入類工具一律擋下。
//!
//! MCP：程式碼目前無 `readOnlyHint` 欄位（server_tool 未宣告 annotations），依 lead 指示
//! 「若目前程式拿不到 readOnlyHint，在 Reply 說明缺在哪裡，由 lead 決定是否拆出，
//! 不要自行改成全部放行」。因此 MCP 工具（`mcp__<server>__<tool>`）先全部擋下，
//! 文字 `Cannot call <工具> while in plan mode.`。缺 readOnlyHint 已於本單 Reply 說明。

use std::path::{Path, PathBuf};

use oh_my_moda_config::plans_dir::resolve_plans_dir;
use oh_my_moda_config::settings::PermissionMode;
use crate::tool::file_access::FileTarget;

use super::tool_permission::is_readonly_tool;

/// plan 模式下是否應擋下此工具。
///
/// 回傳 `Some((msg, true))` 表示擋下，`msg` 為工具結果文字，`is_error` 固定 `true`。
/// 回傳 `None` 表示不擋，交由後續權限流程（詢問/執行/拒絕）。
pub(super) fn plan_gate(
    plan_mode: PermissionMode,
    tool_name: &str,
    requires_permission: bool,
    target: Option<&FileTarget>,
    plans_dir: Option<&Path>,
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
    // MCP 工具：程式碼目前無 `readOnlyHint` 欄位（server_tool 未宣告 annotations），依 lead
    // 指示先全部擋下（不自行放行 readOnlyHint: true，避免違反 README 表格）。缺欄位已於 Reply 說明。
    if tool_name.starts_with("mcp__") {
        return Some((format!("Cannot call {tool_name} while in plan mode."), true));
    }
    // 非唯讀 Bash：不由 plan 檢查擋下，照一般權限規則詢問、執行或拒絕（D-162）。
    if tool_name == "bash" {
        return None;
    }
    // 檔案編輯工具（有 target 且需要權限）：計畫檔例外可寫，其餘擋下。
    if let Some(t) = target {
        let is_plan_file = plans_dir.is_some_and(|pd| {
            t.path()
                .to_str()
                .map_or(false, |p| PathBuf::from(p).starts_with(pd))
        });
        if is_plan_file {
            return None;
        }
        let path = t.path().to_str().unwrap_or(t.raw());
        return Some((format!("Cannot write to {path} while in plan mode."), true));
    }
    // 其他需要權限的工具：先擋下（lead 規格若不同再改）。
    Some((format!("tool \"{tool_name}\" not executed: plan mode — present the plan via ExitPlanMode for approval"), true))
}

/// 以 `plansDirectory` 設定解析的絕對目錄（展開 `~`；失敗則回 None）。
pub(super) fn plans_dir_from_setting(setting: &str) -> Option<PathBuf> {
    resolve_plans_dir(setting).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use oh_my_moda_config::settings::PermissionMode;
    use std::path::PathBuf;

    fn dummy_target(raw: &str) -> FileTarget {
        // 僅供型別參考，不實際建構；FileTarget 無公開簡單建構子。
        let _ = raw;
        panic!("dummy_target 不應被呼叫，僅為型別參考");
    }

    #[test]
    fn plan_gate_blocks_write_in_plan_mode() {
        let (msg, is_error) = plan_gate(PermissionMode::Plan, "write", true, None, None).unwrap();
        assert!(is_error);
        assert!(msg.contains("Cannot write to"));
        assert!(msg.contains("plan mode"));
    }

    #[test]
    fn plan_gate_blocks_edit_in_plan_mode() {
        let (msg, _) = plan_gate(PermissionMode::Plan, "edit", true, None, None).unwrap();
        assert!(msg.contains("Cannot write to"));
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

    #[test]
    fn plan_gate_does_not_block_bash() {
        // 非唯讀 Bash 不由 plan 擋，照權限規則。
        assert!(plan_gate(PermissionMode::Plan, "bash", true, None, None).is_none());
    }

    #[test]
    fn plan_gate_blocks_mcp_tool() {
        let (msg, is_error) = plan_gate(PermissionMode::Plan, "mcp__fs__write", true, None, None).unwrap();
        assert!(is_error);
        assert_eq!(msg, "Cannot call mcp__fs__write while in plan mode.");
    }

    #[test]
    fn plan_gate_blocks_mcp_tool_readonly_hint_unknown() {
        // 無 readOnlyHint 欄位，先擋下。
        assert!(plan_gate(PermissionMode::Plan, "mcp__fs__read", true, None, None).is_some());
    }

    #[test]
    fn plans_dir_from_setting_expands_tilde() {
        let dir = plans_dir_from_setting("~/.moda/plans").expect("expand ~");
        assert!(dir.to_string_lossy().contains(".moda/plans"));
        assert!(!dir.to_string_lossy().starts_with("~"));
    }

    #[test]
    fn dummy_target_ref_unused() {
        let _ = dummy_target;
    }
}
