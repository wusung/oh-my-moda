//! D-077：moda（OpenAI 相容）請求的 `messages`。
//!
//! `prompt` 是 `AgenticLoop::format_messages_for_openai` 產生的 OpenAI 訊息陣列
//! （JSON 字串）。原本整串被包成單一 user 訊息，歷史的 assistant 回覆、
//! tool_calls 與 tool_call_id 配對全部變成 user 文字；現在直接展開成 messages，
//! 角色與配對原樣保留。不是訊息陣列（例：一般文字 prompt）時維持單一 user 訊息。

use serde_json::{Value, json};

/// 由 `prompt` 組出 chat/completions 的 `messages`。
pub(crate) fn prompt_messages(prompt: &str) -> Vec<Value> {
    match serde_json::from_str::<Value>(prompt) {
        Ok(Value::Array(items)) if !items.is_empty() && items.iter().all(is_message) => {
            items.into_iter().map(strip_private_fields).collect()
        }
        _ => vec![json!({"role": "user", "content": prompt})],
    }
}

fn is_message(v: &Value) -> bool {
    v.get("role").and_then(Value::as_str).is_some()
}

/// `is_error` 是 ommd 內部給 anthropic `tool_result` 用的欄位，不屬於 OpenAI 格式。
fn strip_private_fields(mut v: Value) -> Value {
    if let Some(obj) = v.as_object_mut() {
        obj.remove("is_error");
    }
    v
}

#[cfg(test)]
mod tests;
