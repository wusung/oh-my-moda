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

/// 背景工作階段紀錄中的權限模式辨識結果（D-397）。
#[derive(Debug)]
enum RecordedModeState {
    /// 紀錄的欄位存在且可辨識，應覆蓋啟動旗標。
    Valid(PermissionMode),
    /// 紀錄的欄位存在但值無法辨識；不會採用較寬的模式，回退 Manual。
    Unrecognised,
    /// 無連結、無紀錄、或無此欄位；以啟動旗標／settings defaultMode 為準。
    Absent,
}

/// 背景工作階段紀錄中記下的權限模式（D-397）。
fn recorded_permission_mode_state() -> RecordedModeState {
    let Some(id) = trust::linked_record_id() else {
        eprintln!("D397 DEBUG recorded_permission_mode_state: linked_record_id() = None");
        return RecordedModeState::Absent;
    };
    eprintln!("D397 DEBUG recorded_permission_mode_state: linked_record_id() = Some({id})");
    let store = BackgroundSessionStore::with_default_dir();
    let Ok(record) = store.find_or_err(id) else {
        eprintln!("D397 DEBUG recorded_permission_mode_state: find_or_err({id}) failed");
        return RecordedModeState::Absent;
    };
    let Some(mode) = record.permission_mode.as_deref() else {
        eprintln!("D397 DEBUG recorded_permission_mode_state: permission_mode field absent");
        return RecordedModeState::Absent;
    };
    eprintln!("D397 DEBUG recorded_permission_mode_state: record.permission_mode = {mode:?}");
    match PermissionMode::from_str_value(mode) {
        Ok(m) => {
            eprintln!("D397 DEBUG recorded_permission_mode_state: parsed as Valid({m:?})");
            RecordedModeState::Valid(m)
        }
        // 無法辨識的值不得導致較寬的模式，靜默回退 Manual（避免額外 stderr 輸出干擾 attach pty 時序）。
        Err(_) => {
            eprintln!("D397 DEBUG recorded_permission_mode_state: unrecognised, falling back to Unrecognised");
            RecordedModeState::Unrecognised
        }
    }
}

/// 先以 D-057 `apply_permission_mode` 套用 `--permission-mode`（含 REQ-173 閘門），
/// 旗標被閘門擋下時補 FR-173-09 警告，再依最終模式補上說明（啟動警告列印前呼叫）。
/// D-397：背景工作階段紀錄的模式覆蓋啟動旗標與 settings defaultMode；無連結或無欄位時以旗標為準。
/// 無法辨識的紀錄值不會導致較寬的模式（如 Plan），而是回退 Manual（安全預設）。
pub(crate) fn apply_mode_with_notice(settings: &mut Settings, mode: Option<PermissionMode>, warnings: &mut Vec<String>) {
    let recorded_state = recorded_permission_mode_state();
    let effective: Option<PermissionMode> = match recorded_state {
        RecordedModeState::Valid(m) => Some(m),
        RecordedModeState::Unrecognised => Some(PermissionMode::Manual),
        RecordedModeState::Absent => mode,
    };
    if let Some(effective) = effective {
        eprintln!("D397 DEBUG apply_mode_with_notice: effective = {effective:?}, calling record_current_permission_mode");
        super::gate_notice::warn_overridden(settings, effective, warnings);
        super::apply_permission_mode(settings, Some(effective));
        // D-397：在 READO 前立即寫回有效模式到背景工作階段紀錄，避免 pty 關閉前寫回尚未完成。
        let _ = super::record_current_permission_mode(settings);
    } else {
        eprintln!("D397 DEBUG apply_mode_with_notice: effective = None (Absent), skipping record write-back");
    }
    warnings.extend(auto_mode_classifier_notice(settings));
}

#[cfg(test)]
mod tests;
