//! D-070：auto 權限模式（settings `defaultMode`／`--permission-mode auto`）且未明示
//! `--permission-prompts auto` 時，啟動於 stderr 如實說明「由權限分類器判定」。
//! 明示 `--permission-prompts auto` 時不走分類器，改由既有 auto-approved 警告說明。

use oh_my_moda_config::settings::{PermissionMode, PermissionPrompts, Settings};

/// 啟動說明文字（不含 auto-approved 字樣；stderr 專用）。
pub(crate) const AUTO_MODE_CLASSIFIER_NOTICE: &str = "ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: --permission-mode bypassPermissions or acceptEdits, or --permission-prompts auto to approve all without the classifier.";

/// 是否需要說明（依閘門套用後的 mode／prompts 判定）。
pub(crate) fn needs_notice(settings: &Settings) -> bool {
    let (mode, prompts) = oh_my_moda_config::permission_gate::apply_gate(
        settings.permissions.mode,
        settings.permissions.prompts,
        &settings.disable_bypass_gate,
        &settings.disable_auto_gate,
    );
    mode == PermissionMode::Auto && prompts != PermissionPrompts::Auto
}

/// 回傳啟動說明；同一行程至多一次。
pub(crate) fn auto_mode_classifier_notice(settings: &Settings) -> Option<String> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static SHOWN: AtomicBool = AtomicBool::new(false);
    if !needs_notice(settings) || SHOWN.swap(true, Ordering::Relaxed) {
        return None;
    }
    Some(AUTO_MODE_CLASSIFIER_NOTICE.to_string())
}

/// 先以 D-057 `apply_permission_mode` 套用 `--permission-mode`（含 REQ-173 閘門），
/// 旗標被閘門擋下時補 FR-173-09 警告，再依最終模式補上說明（啟動警告列印前呼叫）。
pub(crate) fn apply_mode_with_notice(settings: &mut Settings, mode: Option<PermissionMode>, warnings: &mut Vec<String>) {
    if let Some(requested) = mode {
        super::gate_notice::warn_overridden(settings, requested, warnings);
    }
    super::apply_permission_mode(settings, mode);
    // FR-409-04：子行程環境清理啟用時，bypassPermissions 旗標降回預設模式並警告。
    settings.permissions.mode = super::scrub_bypass_warning(settings.permissions.mode, warnings);
    warnings.extend(auto_mode_classifier_notice(settings));
}

#[cfg(test)]
mod tests;
