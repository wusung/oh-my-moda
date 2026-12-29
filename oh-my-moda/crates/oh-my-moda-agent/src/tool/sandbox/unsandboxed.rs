//! `dangerouslyDisableSandbox` 參數只在此解讀（SA-354，REQ-073 FR-073-20）。
//!
//! 權限判定之前先以 [`normalize`] 去掉沒有作用的參數，之後各處只看 [`requested`]，不再各自判斷設定。

use oh_my_moda_config::settings::sandbox::SandboxSettings;
use serde_json::Value;

const PARAM: &str = "dangerouslyDisableSandbox";

/// 設定是否允許在沙箱外執行：沙箱啟用、`bwrap` 可用，而且 `allowUnsandboxedCommands` 為 true。
pub(crate) fn honored(settings: &SandboxSettings) -> bool {
    settings.enabled && settings.allow_unsandboxed_commands && super::availability::get().bwrap().is_some()
}

/// 這次呼叫是否要求在沙箱外執行：工具是 `bash`，而且值為布林 `true`。
pub(crate) fn requested(tool_name: &str, args: &Value) -> bool {
    tool_name == "bash" && args.get(PARAM).and_then(Value::as_bool) == Some(true)
}

/// 參數沒有作用時（設定不允許，或值不是布林 `true`）從 Bash 的參數移除，命令照常在沙箱內執行。
pub(crate) fn normalize(tool_name: &str, args: &mut Value, settings: &SandboxSettings) {
    if tool_name == "bash" && args.get(PARAM).is_some() {
        keep_if(honored(settings), args);
    }
}

fn keep_if(honored: bool, args: &mut Value) {
    if honored && requested("bash", args) {
        return;
    }
    if let Some(args) = args.as_object_mut() {
        args.remove(PARAM);
    }
}

#[cfg(test)]
mod tests;
