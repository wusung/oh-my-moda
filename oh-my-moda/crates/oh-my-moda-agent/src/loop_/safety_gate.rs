//! SA-254 / REQ-248：Bash 呼叫的系統破壞指令預設拒絕閘門（hard boundary，FR-248-03）。
//! 與 `loop_::permission_gate` 分離為獨立模組；拒絕訊息僅說明類別與安全顧慮，
//! 不回顯完整命令（NFR-248-01）。

use crate::loop_::ToolPermission;
use oh_my_moda_config::safety_refusal;

/// 對 Bash 命令做系統破壞指令預設拒絕。命中時回傳 `Some(ToolPermission::Deny)`，
/// 訊息不含完整命令，避免洩漏金鑰、token、憑證；否則 `None`。
pub(super) fn bash_safety_refusal_deny(command: &str) -> Option<ToolPermission> {
    let reason = safety_refusal::safety_refusal_reason(command)?;
    Some(ToolPermission::Deny(format!(
        "permission denied by safety policy: {reason}"
    )))
}
