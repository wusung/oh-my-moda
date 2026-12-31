//! `POST {base_url}/messages` 的請求本體。純函式：不收金鑰與網址，不讀環境變數。

use crate::anthropic::{translate_prompt, translate_tools};
use crate::chat_completions::request::parse_messages;
use crate::thinking::WIRE_KEY;
use crate::tool_call_id::make_portable;
use serde_json::{Value, json};

/// 只送 `model`、`max_tokens`、`messages`、`stream`，有內容才送 `system`、`tools`。
///
/// `origin` 為 `<供應商>/<模型>`：只有同來源、且索引（以 `parse_messages` 的結果計）
/// 不小於 `bound_from` 的 thinking 區塊會回送。
pub(crate) fn build_request(
    model: &str,
    origin: &str,
    max_tokens: u32,
    bound_from: usize,
    prompt: &str,
    tools: Option<&[Value]>,
) -> Value {
    let mut messages = parse_messages(prompt);
    for (index, message) in messages.iter_mut().enumerate() {
        keep_own_thinking(message, origin, index >= bound_from);
    }
    let (system, mut messages) = translate_prompt(&Value::Array(messages).to_string());
    make_portable(&mut messages);
    let mut payload = json!({"model": model, "max_tokens": max_tokens, "messages": messages, "stream": true});
    if let Some(system) = system {
        payload["system"] = json!(system);
    }
    if let Some(tools) = tools.filter(|t| !t.is_empty()) {
        payload["tools"] = json!(translate_tools(tools.to_vec()));
    }
    payload
}

/// 移除訊息原有的 `thinking_blocks`；`allowed` 時只填回本來源 `provider_items` 裡可回送的區塊。
fn keep_own_thinking(message: &mut Value, origin: &str, allowed: bool) {
    let Some(removed) = message.as_object_mut().and_then(|m| m.remove(WIRE_KEY)) else {
        return;
    };
    if !allowed {
        return;
    }
    let own: Vec<Value> = removed
        .as_array()
        .into_iter()
        .flatten()
        .filter(|b| b["type"] == "provider_items" && b["origin"] == origin)
        .filter_map(|b| b["items"].as_array())
        .flatten()
        .filter(|item| super::events::is_sendable(item))
        .cloned()
        .collect();
    if !own.is_empty() {
        message[WIRE_KEY] = Value::Array(own);
    }
}

#[cfg(test)]
mod tests;
