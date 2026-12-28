//! SA-254 / REQ-248：Bash 呼叫的系統破壞指令預設拒絕閘門（hard boundary，FR-248-03）。
//! 與 `loop_::permission_gate` 分離為獨立模組；拒絕訊息僅說明類別與安全顧慮，
//! 不回顯完整命令（NFR-248-01）。

use crate::loop_::ToolPermission;
use crate::tool::sandbox::bash_deny_reason;
use crate::tool::sandbox::credentials::effective_allow_read;
use oh_my_moda_config::permission::deny_read_hit_allowing;
use oh_my_moda_config::safety_refusal;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_config::settings_env::command_home;
use serde_json::Value;
use std::path::Path;

/// 對 Bash 呼叫做三段前置拒絕：denyRead 軟檢查、sandbox 可用性與網路、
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
        // SA-340 裁決 8：文字檢查認得 allowRead，否則 `cat <目錄>/a` 會先被擋下（AC-073-30）。
        // FR-073-18：專案層的 allowRead 若指到憑證位置或其上層，不生效（effective_allow_read）。
        let fs = &settings.sandbox.filesystem;
        let hit = |home: Option<&Path>| {
            let allow = effective_allow_read(&settings.sandbox, cwd, home);
            deny_read_hit_allowing(cmd, &fs.deny_read, &allow, cwd, home)
        };
        // 命令的 `HOME` 可能由設定檔指定，兩個都要檢查（D-145）。
        if let Some(hit) = hit(home).or_else(|| hit(command_home().as_deref())) {
            return Some(ToolPermission::Deny(format!(
                "permission denied by settings: matched sandbox.filesystem.denyRead (soft boundary, not OS-enforced): {hit}"
            )));
        }
    }
    // REQ-073：沙箱不可用而須拒絕，或命令文字含未允許的網域。檔案存取由作業系統限制。
    if let Some(reason) = bash_deny_reason(cmd, &settings.sandbox) {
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
