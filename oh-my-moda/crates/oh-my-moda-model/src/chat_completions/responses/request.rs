//! OpenAI Responses API 請求本體（`POST {base_url}/responses`）。
//! 純函式，不送請求、不讀金鑰環境變數。與 Chat Completions 共用
//! `sanitize_id` 與 `tool_arguments`。

use crate::chat_completions::config::ChatConfig;
use crate::chat_completions::request::{convert_tool, parse_messages, text_content, tool_arguments};
use crate::max_tokens::explicit_max_tokens;
use crate::tool_call_id::sanitize_id;
use crate::thinking::WIRE_KEY;
use serde_json::{Map, Value, json};

/// 建立 Responses API 請求本體。
///
/// 固定欄位：`model`、`stream: true`、`store: false`。不送 `include`、
/// `previous_response_id`、`conversation`、`background`、`temperature`、`top_p`、
/// `stream_options`、`tool_choice`。
pub fn build_request(config: &ChatConfig, prompt: &str, tools: Option<&[Value]>) -> Value {
    let messages = parse_messages(prompt);
    let origin = format!("{}/{}", config.provider_id, config.model);

    let mut instructions = String::new();
    let mut input: Vec<Value> = Vec::new();

    for msg in &messages {
        let role = msg.get("role").and_then(Value::as_str).unwrap_or("user");
        match role {
            "system" => {
                if let Some(content) = text_content(msg) {
                    if !instructions.is_empty() {
                        instructions.push_str("\n\n");
                    }
                    instructions.push_str(&content);
                }
            }
            "user" => input.push(convert_user(msg)),
            "assistant" => input.extend(convert_assistant(msg, &origin)),
            "tool" => input.push(convert_tool_result(msg)),
            _ => {}
        }
    }

    let mut payload = json!({
        "model": config.model,
        "stream": true,
        "store": false,
        "input": input,
    });

    if !instructions.is_empty() {
        payload["instructions"] = json!(instructions);
    }

    if let Some(tools) = tools.filter(|t| !t.is_empty()) {
        payload["tools"] = json!(convert_tool_defs(tools));
    }

    if let Some(limit) = explicit_max_tokens().or(config.limit_output) {
        payload["max_output_tokens"] = json!(limit);
    }

    let mut reasoning = Map::new();
    let mut has_reasoning = false;
    if let Some(effort) = &config.effort {
        if config.effort_levels.iter().any(|e| e == effort) {
            reasoning.insert("effort".to_string(), json!(effort));
            has_reasoning = true;
        }
    }
    if config.reasoning_summary {
        reasoning.insert("summary".to_string(), json!("auto"));
        has_reasoning = true;
    }
    if has_reasoning {
        payload["reasoning"] = json!(reasoning);
    }

    payload
}

/// user 訊息：文字區塊 → `input_text`；`image_url` → `input_image`。
fn convert_user(msg: &Value) -> Value {
    let blocks: Vec<Value> = match msg.get("content") {
        Some(Value::String(text)) => vec![json!({"type": "input_text", "text": text})],
        Some(Value::Array(arr)) => arr.iter().map(convert_user_block).collect(),
        _ => Vec::new(),
    };
    json!({"type": "message", "role": "user", "content": blocks})
}

fn convert_user_block(block: &Value) -> Value {
    match block.get("type").and_then(Value::as_str) {
        Some("image_url") => json!({
            "type": "input_image",
            "image_url": block
                .get("image_url")
                .and_then(|o| o.get("url").and_then(Value::as_str))
                .unwrap_or(""),
        }),
        _ => json!({
            "type": "input_text",
            "text": block.get("text").and_then(Value::as_str).unwrap_or(""),
        }),
    }
}

/// assistant 訊息：有可用 `provider_items` 時依項目順序重建；否則以純文字＋
/// `function_call` 輸出。不回傳 `reasoning` 欄位（推理由 `provider_items` 原樣重建）。
fn convert_assistant(msg: &Value, origin: &str) -> Vec<Value> {
    let text = text_content(msg).unwrap_or_default();
    let tool_calls = msg.get("tool_calls").and_then(Value::as_array);

    let provider_items = extract_provider_items(msg);
    let usable = provider_items
        .map(|p| is_usable(p, origin, tool_calls.map(|v| &**v), &text))
        .unwrap_or(false);

    if usable {
        let items = provider_items
            .unwrap()
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        rebuild_from_items(&items, &text, tool_calls.map(|v| &**v))
    } else {
        convert_assistant_plain(msg)
    }
}

/// 從訊息的 `thinking_blocks` 取出 `provider_items` 區塊。
fn extract_provider_items(message: &Value) -> Option<&Value> {
    message
        .get(WIRE_KEY)
        .and_then(Value::as_array)?
        .iter()
        .find(|b| b.get("type").and_then(Value::as_str) == Some("provider_items"))
}

/// `provider_items` 是否可用：origin 相符、`function_call` 的 call_id 與
/// `tool_calls` 的 id 集合與數量相同、`message` 的 bytes 加總等於文字長度
/// 且每個切點都在 UTF-8 字元邊界上。
fn is_usable(
    provider_items: &Value,
    origin: &str,
    tool_calls: Option<&[Value]>,
    text: &str,
) -> bool {
    if provider_items.get("origin").and_then(Value::as_str) != Some(origin) {
        return false;
    }
    let items = provider_items
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let fc_items: Vec<&Value> = items
        .iter()
        .filter(|i| i.get("type").and_then(Value::as_str) == Some("function_call"))
        .collect();
    let tool_call_ids: Vec<String> = tool_calls
        .map(|calls| {
            calls
                .iter()
                .filter_map(|c| c.get("id").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();
    if fc_items.len() != tool_call_ids.len() {
        return false;
    }
    let mut fc_ids: Vec<String> = fc_items
        .iter()
        .filter_map(|i| i.get("call_id").and_then(Value::as_str).map(String::from))
        .collect();
    fc_ids.sort_unstable();
    let mut tc_ids = tool_call_ids;
    tc_ids.sort_unstable();
    if fc_ids != tc_ids {
        return false;
    }

    let mut pos: usize = 0;
    let mut total = 0usize;
    for item in &items {
        if item.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let bytes = item.get("bytes").and_then(Value::as_u64).unwrap_or(0) as usize;
        let Some(end) = pos.checked_add(bytes) else { return false; };
        if bytes > 0 && text.get(pos..end).is_none() {
            return false;
        }
        pos = end;
        total += bytes;
    }
    total == text.len()
}

/// 依 `items` 順序重建：`reasoning` 原樣；`message` 切出對應文字並帶回 `phase`；
/// `function_call` 以 `call_id` 找 `tool_calls`。
fn rebuild_from_items(items: &[Value], text: &str, tool_calls: Option<&[Value]>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut pos: usize = 0;
    for item in items {
        match item.get("type").and_then(Value::as_str) {
            Some("reasoning") => {
                // 推理項目原樣，不增刪任何欄位。
                out.push(item.clone());
            }
            Some("message") => {
                let bytes = item.get("bytes").and_then(Value::as_u64).unwrap_or(0) as usize;
                let cut = text.get(pos..pos + bytes).unwrap_or("");
                pos += bytes;
                let mut msg_item = Map::new();
                msg_item.insert("type".to_string(), json!("message"));
                msg_item.insert("role".to_string(), json!("assistant"));
                msg_item.insert(
                    "content".to_string(),
                    json!([{"type": "output_text", "text": cut}]),
                );
                if let Some(phase) = item.get("phase").cloned() {
                    msg_item.insert("phase".to_string(), phase);
                }
                out.push(Value::Object(msg_item));
            }
            Some("function_call") => {
                let call_id = item.get("call_id").and_then(Value::as_str).unwrap_or("").to_string();
                let tool_call = tool_calls.and_then(|calls| {
                    calls.iter().find(|c| c.get("id").and_then(Value::as_str) == Some(call_id.as_str()))
                });
                let name = tool_call
                    .and_then(|c| c.get("function").and_then(|f| f.get("name").and_then(Value::as_str)))
                    .unwrap_or("")
                    .to_string();
                let args = tool_call
                    .and_then(|c| c.get("function").and_then(|f| f.get("arguments")))
                    .cloned()
                    .unwrap_or(json!("{}"));
                out.push(function_call_block(&call_id, &name, args));
            }
            _ => {}
        }
    }
    out
}

/// assistant 訊息無可用 `provider_items`：有文字時先送 `output_text`，再依序
/// 送每個 `function_call`。
fn convert_assistant_plain(msg: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let text = text_content(msg).unwrap_or_default();
    if !text.is_empty() {
        out.push(json!({
            "type": "message",
            "role": "assistant",
            "content": [{"type": "output_text", "text": text}],
        }));
    }
    if let Some(calls) = msg.get("tool_calls").and_then(Value::as_array) {
        for call in calls {
            let id = call.get("id").and_then(Value::as_str).unwrap_or("").to_string();
            let func = call.get("function").cloned().unwrap_or(Value::Null);
            let name = func
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let args = func.get("arguments").cloned().unwrap_or(json!("{}"));
            out.push(function_call_block(&id, &name, args));
        }
    }
    out
}

/// 建構 function_call 輸入項目（請求本體），由 `rebuild_from_items` 與
/// `convert_assistant_plain` 共用，避免兩份重複規則。
fn function_call_block(call_id: &str, name: &str, args: Value) -> Value {
    json!({
        "type": "function_call",
        "call_id": sanitize_id(call_id),
        "name": name,
        "arguments": tool_arguments(args),
    })
}

/// 工具結果：`function_call_output`；`is_error` 時開頭加 `Error: `。
fn convert_tool_result(msg: &Value) -> Value {
    // id 與文字（含 `Error: ` 前綴規則）由既有的 `convert_tool` 取得，不複製規則。
    let converted = super::request::convert_tool(msg);
    let call_id = converted
        .get("tool_call_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let output = converted
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    json!({
        "type": "function_call_output",
        "call_id": call_id,
        "output": output,
    })
}

/// 工具定義：全部在同一層，`strict: false`。
fn convert_tool_defs(tools: &[Value]) -> Vec<Value> {
    tools.iter().map(convert_tool_def).collect()
}

fn convert_tool_def(tool: &Value) -> Value {
    let f = if tool.get("type").and_then(Value::as_str) == Some("function") {
        tool.get("function")
            .cloned()
            .unwrap_or(Value::Object(Map::new()))
    } else {
        tool.clone()
    };
    let name = f.get("name").cloned().unwrap_or(Value::Null);
    let description = f.get("description").filter(|v| !v.is_null()).cloned();
    let parameters = f
        .get("input_schema")
        .or(f.get("parameters"))
        .cloned()
        .unwrap_or(json!({"type": "object"}));
    let mut obj = Map::new();
    obj.insert("type".to_string(), json!("function"));
    obj.insert("name".to_string(), name);
    if let Some(d) = description {
        obj.insert("description".to_string(), d);
    }
    obj.insert("parameters".to_string(), parameters);
    obj.insert("strict".to_string(), json!(false));
    Value::Object(obj)
}

#[cfg(test)]
mod tests;

