//! D-070：Auto 模式放行前的分類器閘門。
//!
//! - 明示 `--permission-prompts auto`（`prompts == Auto`）＝使用者選擇全部核准：不走分類器，
//!   直接放行（deny 規則與硬性邊界在 `decide()` 之前／之內已處理，仍優先拒絕）。
//! - 其餘情況由權限分類器判定；拒絕或不可用時，tool_result 寫明原因與覆寫方式。

use std::future::Future;

use oh_my_moda_config::settings::PermissionPrompts;

use super::ToolPermission;
use crate::classifier::ClassifierDecision;

/// 分類器拒絕／不可用時附在 tool_result 的覆寫方式。
pub(crate) const OVERRIDE_HINT: &str = "To override: rerun with --permission-mode bypassPermissions or --permission-mode acceptEdits (or --permission-prompts auto to skip the classifier).";

/// 分類器拒絕（verdict = deny）時的 tool_result 文字。
pub(crate) fn classifier_denied_msg(detail: &str) -> String {
    format!("auto mode: permission classifier denied this tool call (分類器拒絕): {detail}. {OVERRIDE_HINT}")
}

/// 分類器不可用（無法取得 verdict）時的 tool_result 文字。
pub(crate) fn classifier_unavailable_msg(detail: &str) -> String {
    format!("auto mode: permission classifier unavailable (分類器不可用): {detail} {OVERRIDE_HINT}")
}

/// Auto 模式的放行判定。`classify` 只在需要分類器時才 await（明示 prompts=auto 時不送出請求）。
pub(super) async fn gate<F>(prompts: PermissionPrompts, interactive: bool, classify: F) -> ToolPermission
where
    F: Future<Output = ClassifierDecision>,
{
    if prompts == PermissionPrompts::Auto {
        return ToolPermission::Allow;
    }
    match classify.await {
        ClassifierDecision::Allow => ToolPermission::Allow,
        ClassifierDecision::Deny(msg) => ToolPermission::Deny(classifier_denied_msg(&msg)),
        ClassifierDecision::Failed(msg) if interactive => ToolPermission::ClassifierFailed(msg),
        // 分類器不可用：回傳 ClassifierFailed，由 classifier_failed_denied 處理——
        // 互動時強制詢問使用者，非互動時拒絕（fail-closed，FR-180-05 / SA-133）。
        ClassifierDecision::Failed(msg) => ToolPermission::ClassifierFailed(msg),
    }
}

#[cfg(test)]
mod tests;
