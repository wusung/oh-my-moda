//! Chat Completions 協定的請求本體（REQ-323 第 1b 批，段一）。
//!
//! 內部訊息與工具定義 → 送給供應商的請求 JSON。只負責組裝本體；送出與
//! 串流由 client.rs / events.rs 負責。不讀金鑰環境變數、不呼叫
//! custom_headers::apply、不呼叫 resolve_max_tokens（設計規則 7、9）。

use serde_json::{Value, json};

use super::config::{ChatConfig, MaxTokensField};

/// 工具定義（內部格式：`{type:"function", function:{name, parameters}}`）。
pub type ToolDef = Value;

/// 工具呼叫：內部格式（{id, name, arguments}）。
pub type ToolCall = Value;

/// 建立 Chat Completions 請求本體（`POST {base_url}/chat/completions`）。
///
/// 不帶 `tool_choice`、`thinking`、`cache_control`；帶 `stream: true`
//! 與 `stream_options.include_usage: true`（設計規則 10）。
pub fn build_request(
    config: &ChatConfig,
    messages: &[Value],
    tools: Option<&[ToolDef]>,
) -> Value {
    let mut payload = json!({
        "model": config.model,
        "stream": true,
        "stream_options": {"include_usage": true},
    });

    // 輸出上限：明確設定 > limit_output > 不送；不套用 32000 預設。
    if let Some(limit) = super::max_tokens::explicit_max_tokens().or(config.limit_output) {
        payload[config.max_tokens_field.as_str()] = json!(limit);
    }

    payload["messages"] = json!(convert_messages(messages));

    if let Some(tools) = tools.filter(|t| !t.is_empty()) {
        payload["tools"] = json!(tools);
    }

    // effort 在 effort_levels 內才送 reasoning_effort。
    if let Some(effort) = &config.effort {
        if config.effort_levels.iter().any(|e| e == effort) {
            payload["reasoning_effort"] = json!(effort);
        }
    }

    payload
}

/// 將內部訊息轉成 Chat Completions 訊息陣列。
///
/// - 相鄰的 `user` 訊息合併，以空行相隔（設計規則 10）。
/// - 移除 `thinking_blocks` 與 `is_error`；`is_error` 為真時，內容開頭
//!   加 `Error:`，已有時不重複。
fn convert_messages(messages: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for msg in messages {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        match role {
            "user" => {
                let content = user_content(msg);
                if let Some(last) = out.last_mut() {
                    if last.get("role").and_then(Value::as_str) == Some("user") {
                        let existing = last
                            .get("content")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let merged = if existing.is_empty() {
                            content
                        } else if content.is_empty() {
                            existing
                        } else {
                            format!("{existing}\n\n{content}")
                        };
                        last["content"] = json!(merged);
                        continue;
                    }
                }
                out.push(json!({"role": "user", "content": content}));
            }
            "assistant" => {
                let mut blocks: Vec<Value> = Vec::new();
                if let Some(text) = msg.get("content").and_then(Value::as_str) {
                    if !text.is_empty() {
                        blocks.push(json!({"type": "text", "text": text}));
                    }
                }
                if let Some(calls) = msg.get("tool_calls").and_then(Value::as_array) {
                    for call in calls {
                        blocks.push(convert_tool_call(call));
                    }
                }
                if blocks.is_empty() {
                    blocks.push(json!({"type": "text", "text": ""}));
                }
                out.push(json!({"role": "assistant", "content": blocks}));
            }
            "tool" => {
                let content = msg.get("content").and_then(Value::as_str).unwrap_or("");
                let is_error = msg.get("is_error").and_then(Value::as_bool).unwrap_or(false);
                let text = if is_error && !content.starts_with("Error: ") {
                    format!("Error: {content}")
                } else {
                    content.to_string()
                };
                let id = msg
                    .get("tool_call_id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                out.push(json!({
                    "role": "tool",
                    "tool_call_id": id,
                    "content": text,
                }));
            }
            _ => {}
        }
    }
    out
}

/// `user` 訊息的內容：文字時回傳字串；陣列時取文字區塊；移除 thinking_blocks。
fn user_content(msg: &Value) -> String {
    match msg.get("content") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(blocks)) => {
            let parts: Vec<String> = blocks
                .iter()
                .filter_map(|b| {
                    if b.get("type").and_then(Value::as_str) == Some("text") {
                        b.get("text").and_then(Value::as_str).map(str::to_string)
                    } else {
                        None
                    }
                })
                .collect();
            parts.join("\n")
        }
        _ => String::new(),
    }
}

/// 轉換單一工具呼叫：id 只保留英數、`_`、`-`；不同原 id 不得變成相同值。
fn convert_tool_call(call: &Value) -> Value {
    let id = call.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let name = call
        .get("function")
        .and_then(|f| f.get("name").and_then(Value::as_str))
        .unwrap_or("")
        .to_string();
    let args = call
        .get("function")
        .and_then(|f| f.get("arguments"))
        .cloned()
        .unwrap_or(json!({}));
    Value::Object(
        serde_json::Map::from_iter([
            ("id".to_string(), json!(sanitize_tool_id(&id))),
            ("type".to_string(), json!("function")),
            (
                "function".to_string(),
                json!({"name": name, "arguments": args}),
            ),
        ]),
    )
}

/// 工具 id 只保留英數、`_`、`-`，其餘換成 `_`。
fn sanitize_tool_id(id: &str) -> String {
    id.chars().map(|c| if is_id_char(c) { c } else { '_' }).collect()
}

fn is_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

#[cfg(test)]
mod tests;
