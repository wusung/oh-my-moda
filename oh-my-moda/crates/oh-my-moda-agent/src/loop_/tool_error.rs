//! D-038：tool_result 的 `is_error` 只由結構化結果決定，不以輸出字串猜測。
//! 對標 Claude Code：Bash 非 0 結束碼（或被訊號中止、無結束碼）回 is_error=true；
//! 其他失敗（權限／hook 拒絕、找不到工具、invoke 回 Err）由 process_tool_call 直接標記（D-035）。
use serde_json::Value;

/// 工具 invoke 回 Ok 時，結果是否代表執行失敗。
/// 只認 exec 形狀（bash 工具：`status` 欄位＋字串 `stdout`/`stderr`），與 tool_render 的判定一致。
pub(super) fn invoke_result_failed(result: &Value) -> bool {
    let Value::Object(map) = result else { return false };
    let Some(status) = map.get("status") else { return false };
    let exec_shape = map.get("stdout").is_some_and(Value::is_string)
        || map.get("stderr").is_some_and(Value::is_string);
    exec_shape && (status.is_null() || status.as_i64().is_some_and(|c| c != 0))
}
