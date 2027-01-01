//! 被略過的權限規則（REQ-401 FR-401-06）。只列出，不計入安裝問題數。

use oh_my_moda_config::permission_rules::PermissionRuleIssue;

/// 沒有無效規則時回空字串。
pub(super) fn section(issues: &[PermissionRuleIssue]) -> String {
    if issues.is_empty() {
        return String::new();
    }
    let lines = issues.iter().map(|i| format!("- '{}' (layer: {}, source: {}): {}\n", i.rule, i.layer, i.source, i.reason));
    format!("\nPermission rules not in effect\n{}", lines.collect::<String>())
}
