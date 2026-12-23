use serde_json::{json, Value};

/// 將 `generate` 的 `prompt` 字串（由 `format_messages_for_openai` 產生的
/// OpenAI 格式 JSON 陣列，或純文字）轉成 `messages` 陣列。
///
/// - 不是 JSON 陣列 → 回單一 user 訊息（與現行行為相同）；
///   空陣列 → 同樣回單一 user（避免送出空 messages）；
/// - 是陣列 → 逐則複製；`role == "tool"` 的訊息移除 `is_error` 欄位，
///   `role == "assistant"` 的訊息移除 `thinking_blocks`（D-089：只供 anthropic 回送）；
///   其他欄位（role、content、tool_calls、tool_call_id）原樣保留；
/// - 相鄰的 user 訊息合併成一則，`content` 為各自獨立的文字區塊（D-198）。
pub(crate) fn prompt_messages(prompt: &str) -> Vec<Value> {
    let arr = match serde_json::from_str::<Value>(prompt) {
        Ok(Value::Array(a)) => a,
        _ => {
            // 純文字或非陣列 JSON：當作單一 user 訊息。
            return vec![json!({"role": "user", "content": prompt})];
        }
    };

    if arr.is_empty() {
        return vec![json!({"role": "user", "content": prompt})];
    }

    let messages = arr.iter().map(|msg| {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        if role == "tool" {
            let mut m = msg.clone();
            m.as_object_mut().expect("tool message is an object").remove("is_error");
            m
        } else if msg.get(crate::thinking::WIRE_KEY).is_some() {
            let mut m = msg.clone();
            m.as_object_mut().expect("message with a field is an object").remove(crate::thinking::WIRE_KEY);
            m
        } else {
            msg.clone()
        }
    });
    merge_adjacent_users(messages)
}

fn merge_adjacent_users(messages: impl Iterator<Item = Value>) -> Vec<Value> {
    let is_user = |m: &Value| m["role"] == "user";
    let mut out: Vec<Value> = Vec::new();
    for msg in messages {
        match out.last_mut().filter(|last| is_user(last) && is_user(&msg)) {
            Some(last) => {
                let mut blocks = text_blocks(last["content"].take());
                blocks.extend(text_blocks(msg["content"].clone()));
                last["content"] = Value::Array(blocks);
            }
            None => out.push(msg),
        }
    }
    out
}

fn text_blocks(content: Value) -> Vec<Value> {
    match content {
        Value::Array(blocks) => blocks,
        text => vec![json!({"type": "text", "text": text})],
    }
}

#[cfg(test)]
mod tests;
