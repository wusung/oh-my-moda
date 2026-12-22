//! SA-254 / REQ-248：Bash 呼叫的系統破壞指令預設拒絕閘門（hard boundary，FR-248-03）。
//! 與 `loop_::permission_gate` 分離為獨立模組；拒絕訊息僅說明類別與安全顧慮，
//! 不回顯完整命令（NFR-248-01）。

use crate::loop_::ToolPermission;
use crate::tool::sandbox::bash_deny_reason;
use oh_my_moda_config::permission::deny_read_hit;
use oh_my_moda_config::safety_refusal;
use oh_my_moda_config::settings::Settings;
use serde_json::Value;
use std::path::Path;

/// 對 Bash 呼叫做三段前置拒絕：denyRead 軟檢查、sandbox 寫入／網路／excludedCommands、
/// 系統破壞指令。命中任一段回傳 `Some(ToolPermission::Deny)`，否則 `None`。
/// 訊息不含完整命令，避免洩漏金鑰、token、憑證。（SA-305：從 permission_gate 拆出，降低該函式行數）
pub(super) fn bash_pre_deny_checks(
    tool_name: &str,
    tool_args: &Value,
    settings: &Settings,
    cwd: &Path,
    home: Option<&Path>,
) -> Option<ToolPermission> {
    if tool_name != "bash" {
        return None;
    }
    let Some(cmd) = tool_args.get("command").and_then(Value::as_str) else {
        return None;
    };
    // denyRead 軟檢查（FR-153-18 Phase 1）：僅 Bash；fail-closed 由 decide() 鉗制。
    if !settings.permissions_fail_closed {
        if let Some(hit) = deny_read_hit(cmd, &settings.sandbox.filesystem.deny_read, cwd, home) {
            return Some(ToolPermission::Deny(format!(
                "permission denied by settings: matched sandbox.filesystem.denyRead (soft boundary, not OS-enforced): {hit}"
            )));
        }
    }
    // REQ-073：sandbox.enabled 時對 Bash 套用寫入／網路／excludedCommands 限制。
    if let Some(reason) = bash_deny_reason(cmd, &settings.sandbox, cwd, home) {
        return Some(ToolPermission::Deny(format!("permission denied by settings: {reason}")));
    }
    // REQ-248 / SA-254：系統破壞指令預設拒絕（hard boundary，FR-248-03）。
    bash_safety_refusal_deny(cmd)
}

/// 對 Bash 命令做系統破壞指令預設拒絕。命中時回傳 `Some(ToolPermission::Deny)`，
/// 訊息不含完整命令，避免洩漏金鑰、token、憑證；否則 `None`。
pub(super) fn bash_safety_refusal_deny(command: &str) -> Option<ToolPermission> {
    let reason = safety_refusal::safety_refusal_reason(command)?;
    Some(ToolPermission::Deny(format!(
        "permission denied by safety policy: {reason}"
    )))
}
