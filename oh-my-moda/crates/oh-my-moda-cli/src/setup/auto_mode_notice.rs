//! D-070：auto 權限模式（settings `defaultMode`／`--permission-mode auto`）且未明示
//! `--permission-prompts auto` 時，啟動於 stderr 如實說明「由權限分類器判定」。
//! 明示 `--permission-prompts auto` 時不走分類器，改由既有 auto-approved 警告說明。

use crate::commands::background::{BackgroundSessionStore, trust};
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

/// 背景工作階段紀錄中記下的權限模式（D-397）。
/// 無連結、非 background 行程、無欄位、或值無法辨識時回傳 None；無法辨識的值於 stderr
/// 警告，且不會導致較寬的模式（退回啟動旗標／settings defaultMode）。
fn recorded_permission_mode() -> Option<PermissionMode> {
    let id = trust::linked_record_id()?;
    let record = BackgroundSessionStore::with_default_dir().find_or_err(id).ok()?;
    let mode = record.permission_mode.as_deref()?;
    match PermissionMode::from_str_value(mode) {
        Ok(m) => Some(m),
        Err(_) => {
            eprintln!(
                "ommd: warning: background session {id} records an unrecognised permission mode \"{mode}\", \
                 ignoring it and using the start-up mode."
            );
            None
        }
    }
}

/// 先以 D-057 `apply_permission_mode` 套用 `--permission-mode`（含 REQ-173 閘門），
/// 旗標被閘門擋下時補 FR-173-09 警告，再依最終模式補上說明（啟動警告列印前呼叫）。
/// D-397：背景工作階段紀錄的模式覆蓋啟動旗標與 settings defaultMode；無連結或無欄位時以旗標為準。
pub(crate) fn apply_mode_with_notice(settings: &mut Settings, mode: Option<PermissionMode>, warnings: &mut Vec<String>) {
    let effective = recorded_permission_mode().or(mode);
    if let Some(requested) = effective {
        super::gate_notice::warn_overridden(settings, requested, warnings);
    }
    super::apply_permission_mode(settings, effective);
    warnings.extend(auto_mode_classifier_notice(settings));
}

#[cfg(test)]
mod tests;
