use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts};
use super::ToolPermission;

/// D-009：deny/auto 路徑的 `Prompt` 原因不得殘留 Manual mode 說詞。
///
/// 純 Manual 模式（`prompts = User` 且非 `deny_instead_of_prompting`）保留
/// 原始 `reason`；其餘 deny/auto 路徑改用中性說詞，避免與模式語意
/// 矛盾（拒絕／放行行為本身不變）。
/// CC 對標的範圍訊息（`ommd requested permissions to …`，D-066／D-067）不含模式說詞，
/// 原樣保留（`-p` 拒絕時模型要看到 `requested permissions to read from`）。
pub(super) fn on_prompt_permission(
    mode: PermissionMode,
    prompts: PermissionPrompts,
    deny_instead_of_prompting: bool,
    mapped: &str,
    reason: &str,
) -> ToolPermission {
    let reason = if matches!(mode, PermissionMode::Manual)
        && !reason.starts_with("ommd requested permissions to ")
        && (deny_instead_of_prompting || !matches!(prompts, PermissionPrompts::User))
    {
        "per-call approval required"
    } else {
        reason
    };
    if deny_instead_of_prompting {
        ToolPermission::Deny(format!(
            "permission denied by settings: {mapped}（denyInsteadOfPrompting：{reason}）"
        ))
    } else {
        ToolPermission::NeedsPrompt(reason.to_string())
    }
}
