//! 模型送出的工具參數不是有效 JSON（REQ-323 FR-323-20）：不執行工具，回錯誤給模型。
//! `oh-my-moda-model` 解析失敗時把原文放進 `{"_raw_arguments": <原文>}`。

use serde_json::Value;

/// 參數無效時給模型的錯誤；有效時為 `None`。
/// 只有單獨一個 `_raw_arguments` 字串才算，工具自己有同名參數時照常執行。
pub(crate) fn error(tool: &str, args: &Value) -> Option<String> {
    let args = args.as_object()?;
    let invalid = args.len() == 1 && args.get("_raw_arguments").is_some_and(Value::is_string);
    invalid.then(|| format!("The arguments for tool {tool} are not valid JSON, so the tool was not run. Call it again with valid JSON arguments."))
}

#[cfg(test)]
mod tests;
