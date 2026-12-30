//! Chat Completions 協定的請求本體（REQ-323 第 1b 批，段一）。
//!
//! 內部 OpenAI 格式訊息與工具定義 → 送給供應商的 Chat Completions 請求 JSON。
//! 純函式，不送請求、不讀金鑰環境變數、不呼叫 custom_headers::apply、
//! 不呼叫 resolve_max_tokens（設計規則 7、9）。

use crate::max_tokens::explicit_max_tokens;
use super::config::ChatConfig;
use serde_json::{Value, json};

/// 建立 Chat Completions 請求本體（`POST {base_url}/chat/completions`）。
///
/// `prompt` 為內部訊息的 JSON 字串（OpenAI 格式陣列）或純文字；不是 JSON
/// 陣列或為空陣列時，整個字串當作一則 `user` 訊息。不帶 `tool_choice`、
/// `thinking`、`cache_control`；帶 `stream: true` 與
/// `stream_options.include_usage: true`（設計規則 10）。輸出上限：
/// `explicit_max_tokens()` > `limit_output` > 不送；不套用 32000 預設。
pub fn build_request(
    config: &ChatConfig,
    prompt: &str,
    tools: Option<&[Value]>,
) -> Value {
    let messages = convert_messages(parse_messages(prompt));

    let mut payload = json!({
        "model": config.model,
        "stream": true,
        "stream_options": {"include_usage": true},
        "messages": messages,
    });

    if let Some(limit) = explicit_max_tokens().or(config.limit_output) {
        payload[config.max_tokens_field.as_str()] = json!(limit);
    }

    if let Some(tools) = tools.filter(|t| !t.is_empty()) {
        payload["tools"] = json!(convert_tool_defs(tools));
    }

    if let Some(effort) = &config.effort {
        if config.effort_levels.iter().any(|e| e == effort) {
            payload["reasoning_effort"] = json!(effort);
        }
    }

    payload
}

/// 解析 prompt：JSON 陣列則回其中的訊息；否則整個字串當作一則 user 訊息。
fn parse_messages(prompt: &str) -> Vec<Value> {
    match serde_json::from_str::<Value>(prompt) {
        Ok(Value::Array(a)) if !a.is_empty() => a,
        _ => vec![json!({"role": "user", "content": prompt})],
    }
}

/// 將訊息陣列轉成 Chat Completions 格式。
///
/// - `system` 訊息保留，多則以空行合併成一則，置於第一則。
/// - 相鄰的 `user` 訊息合併；兩則皆為字串時以空行相接，否則轉成區陣列後相接。
/// - `assistant`：`content` 為字串（無文字且有工具呼叫時為 `null`），工具呼叫
///   放在獨立的 `tool_calls` 欄位；沒有呼叫時不送 `tool_calls`。
/// - `tool`：`tool_call_id` 同樣做 id 清理；`is_error` 為真時內容開頭加 `Error:`。
fn convert_messages(messages: Vec<Value>) -> Vec<Value> {
    let mut systems: Vec<String> = Vec::new();
    let mut others: Vec<Value> = Vec::new();
    for msg in messages {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        if role == "system" {
            if let Some(content) = text_content(&msg) {
                systems.push(content);
            }
        } else {
            others.push(msg);
        }
    }

    let mut out: Vec<Value> = Vec::new();
    if !systems.is_empty() {
        out.push(json!({"role": "system", "content": systems.join("\n\n")}));
    }

    let mut pending_user: Option<Value> = None;
    for msg in others {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        if role == "user" {
            let msg = normalize_user(msg);
            match &mut pending_user {
                Some(prev) => {
                    let a = prev.get("content").cloned();
                    let b = msg.get("content").cloned();
                    prev["content"] = merge_user_content(a, b);
                }
                None => pending_user = Some(msg),
            }
        } else {
            if let Some(u) = pending_user.take() {
                out.push(u);
            }
            out.push(convert_non_user(&msg));
        }
    }
    if let Some(u) = pending_user.take() {
        out.push(u);
    }
    out
}

/// 訊息的純文字內容：字串原樣；文字區陣列全部為文字時以空行相接成字串。
fn text_content(msg: &Value) -> Option<String> {
    match msg.get("content") {
        Some(Value::String(s)) => Some(s.clone()),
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
            if parts.len() == blocks.len() {
                Some(parts.join("\n\n"))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// 正規化單一 user 訊息：內容為文字區陣列時以空行相接成字串。
fn normalize_user(msg: Value) -> Value {
    let new_content = match msg.get("content") {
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
            if parts.len() == blocks.len() && !blocks.is_empty() {
                Value::String(parts.join("\n\n"))
            } else {
                Value::Array(blocks.clone())
            }
        }
        other => other.cloned().unwrap_or(Value::Null),
    };
    let mut m = msg;
    if let Some(obj) = m.as_object_mut() {
        obj.insert("content".to_string(), new_content);
    }
    m
}

/// 合併兩則 user 內容；皆為字串時以空行相接，否則轉成區陣列後相接。
fn merge_user_content(a: Option<Value>, b: Option<Value>) -> Value {
    match (&a, &b) {
        (Some(Value::String(x)), Some(Value::String(y))) => {
            json!(format!("{x}\n\n{y}"))
        }
        _ => {
            let mut blocks: Vec<Value> = text_blocks_to_array(a);
            blocks.extend(text_blocks_to_array(b));
            json!(blocks)
        }
    }
}

fn text_blocks_to_array(content: Option<Value>) -> Vec<Value> {
    match content {
        Some(Value::Array(blocks)) => blocks,
        Some(Value::String(s)) => vec![json!({"type": "text", "text": s})],
        Some(other) => vec![json!({"type": "text", "text": other.to_string()})],
        None => Vec::new(),
    }
}

/// 轉換非 user 訊息（assistant/tool/其他）。
fn convert_non_user(msg: &Value) -> Value {
    let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
    match role {
        "assistant" => convert_assistant(msg),
        "tool" => convert_tool(msg),
        _ => msg.clone(),
    }
}

fn convert_assistant(msg: &Value) -> Value {
    let content = text_content(msg).unwrap_or_default();
    let has_text = !content.is_empty();
    let calls = msg.get("tool_calls").and_then(Value::as_array);
    let has_tool_calls = calls.is_some_and(|c| !c.is_empty());
    let mut result = serde_json::Map::new();
    result.insert("role".to_string(), json!("assistant"));
    result.insert(
        "content".to_string(),
        if has_tool_calls && !has_text {
            Value::Null
        } else {
            json!(content)
        },
    );
    if has_tool_calls {
        result.insert(
            "tool_calls".to_string(),
            json!(calls.unwrap().iter().map(convert_tool_call).collect::<Vec<_>>()),
        );
    }
    Value::Object(result)
}

fn convert_tool_call(call: &Value) -> Value {
    let id = call.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let func = call.get("function").cloned().unwrap_or(Value::Null);
    let name = func
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let args = func.get("arguments").cloned().unwrap_or(Value::Null);
    Value::Object(
        serde_json::Map::from_iter([
            ("id".to_string(), json!(sanitize_id(&id))),
            ("type".to_string(), json!("function")),
            (
                "function".to_string(),
                json!({"name": name, "arguments": tool_arguments(args)}),
            ),
        ]),
    )
}

/// 工具參數務必是字串：缺少／null／空字串（或字串 `"null"`）送 `"{}"`；
/// 物件轉 JSON 字串；字串原樣送。
fn tool_arguments(args: Value) -> Value {
    match args {
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed == "null" {
                json!("{}")
            } else {
                json!(s)
            }
        }
        Value::Object(_) => json!(args.to_string()),
        _ => json!("{}"),
    }
}

fn convert_tool(msg: &Value) -> Value {
    let id = msg
        .get("tool_call_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let content = msg.get("content").and_then(Value::as_str).unwrap_or("").to_string();
    let is_error = msg.get("is_error").and_then(Value::as_bool).unwrap_or(false);
    let text = if is_error && !content.starts_with("Error: ") {
        format!("Error: {content}")
    } else {
        content
    };
    json!({
        "role": "tool",
        "tool_call_id": sanitize_id(&id),
        "content": text,
    })
}

/// 工具 id 清理：合法字元（英數、`_`、`-`）不變，其餘換成 `_x<十六進位碼點>_`。
/// 例：`functions.Read:0` → `functions_x2e_Read_x3a_0`。
fn sanitize_id(id: &str) -> String {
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

/// 工具定義轉成 `{"type":"function","function":{...}}`；已是該格式則移除
/// `cache_control` 後照送；`{name, description, input_schema}` 轉成 `parameters`。
fn convert_tool_defs(tools: &[Value]) -> Vec<Value> {
    tools.iter().map(convert_tool_def).collect()
}

fn convert_tool_def(tool: &Value) -> Value {
    if tool.get("type").and_then(Value::as_str) == Some("function") {
        let mut f = tool
            .get("function")
            .cloned()
            .unwrap_or(Value::Object(serde_json::Map::new()));
        if let Some(obj) = f.as_object_mut() {
            obj.remove("cache_control");
        }
        return json!({"type": "function", "function": f});
    }
    let mut function = serde_json::Map::new();
    function.insert("name".to_string(), tool.get("name").cloned().unwrap_or(Value::Null));
    if let Some(desc) = tool.get("description").cloned() {
        function.insert("description".to_string(), desc);
    }
    function.insert(
        "parameters".to_string(),
        tool.get("input_schema").cloned().unwrap_or(json!({"type": "object"})),
    );
    json!({"type": "function", "function": Value::Object(function)})
}

#[cfg(test)]
mod tests;
