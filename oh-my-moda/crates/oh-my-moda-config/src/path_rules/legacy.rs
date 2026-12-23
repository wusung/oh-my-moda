//! 改版前的字串比對，只給 deny、ask 使用，避免升級後既有規則靜默失效（FR-298-06）。
//! allow 不得用它放行；唯一的例外是用來「收緊」受保護路徑（見 `newly_allows_protected`）。

use super::FileAccess;
use crate::permission_rules::{pattern_matches, rule_matches};

/// 規則路徑的文字比對模型寫的字串或正規化後的絕對路徑；`*` 可跨越 `/`。
///
/// 改版前只比對模型寫的字串。加上絕對路徑，是因為 allow 的單一斜線規則也比對絕對路徑，
/// deny 若比 allow 窄，換個寫法就會被 allow 放行。
pub(super) fn text_matches(pattern: &str, access: &FileAccess) -> bool {
    pattern_matches(pattern, access.raw) || pattern_matches(pattern, &access.path.to_string_lossy())
}

/// 與改版前完全相同的判定：工具名要相同，且只有 Read、Write、Edit 有可比對的參數。
pub(super) fn rule_matches_as_before(rule: &str, tool: &str, access: &FileAccess) -> bool {
    let has_arg = ["read", "write", "edit"].iter().any(|t| tool.eq_ignore_ascii_case(t));
    rule_matches(rule, tool, has_arg.then_some(access.raw))
}
