use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use super::ToolPermission;

/// D-009：deny/auto 路徑的 `Prompt` 原因不得殘留 Manual mode 說詞。
///
/// 純 Manual 模式（`prompts = User` 且非 `deny_instead_of_prompting`）保留
/// 原始 `reason`；其餘 deny/auto 路徑改用中性說詞，避免與模式語意
/// 矛盾（拒絕／放行行為本身不變）。
pub(super) fn on_prompt_permission(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    deny_instead_of_prompting: bool,
    asks_hook: bool,
    mapped: &str,
    reason: &str,
) -> ToolPermission {
    let reason = if matches!(mode, PermissionMode::Manual)
        && (deny_instead_of_prompting || !matches!(prompts, PermissionPrompts::User))
    {
        "per-call approval required"
    } else {
        reason
    };
    if !deny_instead_of_prompting {
        return ToolPermission::NeedsPrompt(reason.to_string(), Default::default());
    }
    let denied = format!("permission denied by settings: {mapped}（denyInsteadOfPrompting：{reason}）");
    // 有 PermissionRequest hook 時先走到詢問；沒有核准才用這段訊息拒絕（SA-346）。
    if asks_hook {
        ToolPermission::NeedsPrompt(denied, Default::default())
    } else {
        ToolPermission::Deny(denied)
    }
}
