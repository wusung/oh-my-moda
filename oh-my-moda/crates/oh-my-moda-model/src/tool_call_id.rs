//! 工具呼叫 id 可攜式（REQ-323）：把訊息中 `tool_use` 的 `id` 與
//! `tool_result` 的 `tool_use_id` 換成只含合法字元的寫法。
//!
//! 自訂供應商可能回 `functions.Read:0` 這種 id。換回 moda 後，歷史中的 id
//! 只能含英數、`_`、`-`，否則整個請求會被拒絕。兩邊用同一個規則，
//! 配對關係不變。

use serde_json::Value;

/// 工具 id 清理：合法字元（英數、`_`、`-`）不變，其餘換成 `_x<十六進位碼點>_`。
/// 例：`functions.Read:0` → `functions_x2e_Read_x3a_0`。
pub(crate) fn sanitize_id(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for c in id.chars() {
        if is_id_char(c) {
            out.push(c);
        } else {
            out.push_str(&format!("_x{:x}_", c as u32));
        }
    }
    out
}

fn is_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// 把訊息中 `tool_use` 的 `id` 與 `tool_result` 的 `tool_use_id` 換成只含合法字元的寫法。
/// 兩邊用同一個規則，配對關係不變。
pub(crate) fn make_portable(messages: &mut [Value]) {
    for block in messages.iter_mut().filter_map(|m| m.get_mut("content")?.as_array_mut()).flatten() {
        let key = match block.get("type").and_then(Value::as_str) {
            Some("tool_use") => "id",
            Some("tool_result") => "tool_use_id",
            _ => continue,
        };
        if let Some(id) = block.get(key).and_then(Value::as_str) {
            block[key] = Value::String(sanitize_id(id));
        }
    }
}

#[cfg(test)]
mod tests;
