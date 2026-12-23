//! D-038：tool_result 的 `is_error` 只由結構化結果決定，不以輸出字串猜測。
//! 對標 Claude Code：Bash 非 0 結束碼（或被訊號中止、無結束碼）回 is_error=true；
//! 其他失敗（權限／hook 拒絕、找不到工具、invoke 回 Err）由 process_tool_call 直接標記（D-035）。
use serde_json::Value;

use super::{AgenticLoop, ToolPermission};
use crate::tool::file_access::FileTarget;

/// 工具 invoke 回 Ok 時，結果是否代表執行失敗。
/// 只認 exec 形狀（bash 工具：`status` 欄位＋字串 `stdout`/`stderr`），與 tool_render 的判定一致。
pub(super) fn invoke_result_failed(result: &Value) -> bool {
    let Value::Object(map) = result else { return false };
    let Some(status) = map.get("status") else { return false };
    let exec_shape = map.get("stdout").is_some_and(Value::is_string)
        || map.get("stderr").is_some_and(Value::is_string);
    exec_shape && (status.is_null() || status.as_i64().is_some_and(|c| c != 0))
}

/// D-065（REQ-203 FR-203-07、REQ-016 FR-016-07）：模型呼叫不在工具清單的工具時回給模型的訊息。
/// 對標 Claude Code 逐字相同；主代理與子代理共用，不分工具。
pub(super) fn missing_tool_message(name: &str) -> String {
    format!("No such tool available: {name}. {name} is disabled for this session, in subagents as well as here.")
}

impl AgenticLoop {
    /// 權限閘門的入口：不在工具清單的工具沒有東西可執行，不判定權限（不詢問、不送分類器），
    /// 直接交給 process_tool_call 回 `missing_tool_message`。Claude Code 各權限模式
    /// （含 dontAsk、auto）都回同一訊息（D-065）。
    pub(super) async fn registered_tool_gate(&self, tool_name: &str, tool_args: &Value) -> ToolPermission {
        if !self.tools.contains_key(tool_name) {
            return ToolPermission::Allow;
        }
        self.permission_gate(tool_name, tool_args).await
    }

    /// 同上；`target` 是呼叫端已正規化、放行後會拿去執行的檔案（D-148）。
    pub(super) async fn registered_target_gate(&self, tool_name: &str, tool_args: &Value, target: Option<&FileTarget>) -> ToolPermission {
        if !self.tools.contains_key(tool_name) {
            return ToolPermission::Allow;
        }
        self.gate_target(tool_name, tool_args, target).await
    }
}
