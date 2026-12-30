//! `updatedToolOutput` / `updatedMCPToolOutput` 的改寫驗證（SA-346 批次 1c，規則 1～7）。
//!
//! hook 給出的 `updatedToolOutput` 轉成 ommd 送給模型的 `tool_response` 格式。
//! 改寫後的內容沿用 ommd 的格式（例如 Bash 仍是含 stdout、stderr、status 的 JSON，
//! status 用原值）；不得保留原始結果的其他欄位（note、output_file 等可能指向或包含
//! 未遮蔽的完整輸出）。
//!
//! 回傳 `None` 表示不改寫（結構不符、不支援的工具等），由呼叫端發出警告並用原始結果。

use serde_json::{Value, json};

/// 把 hook 的 `updatedToolOutput`/`updatedMCPToolOutput` 轉成 ommd 的 `tool_response`。
/// `original` 是 ommd 已轉好的結果，用於取 `status` 等原值；`updated` 是 hook 給的內容。
pub(super) fn rewrite_tool_output(name: &str, original: &Value, updated: &Value) -> Option<Value> {
    match name {
        "bash" => rewrite_bash(original, updated),
        "read" => rewrite_read(updated),
        "write" => rewrite_write(updated),
        "edit" => rewrite_edit(updated),
        "glob" => rewrite_glob(updated),
        "grep" => rewrite_grep(updated),
        "Agent" | "Skill" | "todowrite" => None,
        _ if name.starts_with("mcp__") => rewrite_mcp(name, updated),
        _ => None,
    }
}

/// 字串欄位；缺或型別錯誤回 None（結構不符，用原始結果）。
fn field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// `{"stdout","stderr","interrupted","isImage"}`；缺前三個或型別錯誤回 None。
fn rewrite_bash(original: &Value, updated: &Value) -> Option<Value> {
    let stdout = field(updated, "stdout")?;
    let stderr = field(updated, "stderr")?;
    let interrupted = updated.get("interrupted").and_then(Value::as_bool)?;
    let mut out = json!({"stdout": stdout, "stderr": stderr, "interrupted": interrupted, "isImage": false});
    if let Some(code) = original["status"].as_i64().filter(|code| *code != 0) {
        out["returnCodeInterpretation"] = json!(format!("Exit code {code} is not an error for this command"));
    }
    for (key, from) in [("backgroundTaskId", "task_id"), ("backgroundOutputPath", "output_file")] {
        if let Some(value) = field(original, from) {
            out[key] = json!(value);
        }
    }
    Some(out)
}

/// `{"type":"text","file":{"filePath","content","numLines","startLine","totalLines?"}}`；缺任何必要欄位回 None。
fn rewrite_read(updated: &Value) -> Option<Value> {
    let rtype = field(updated, "type")?;
    if rtype != "text" {
        return None;
    }
    let file = updated.get("file")?.as_object()?;
    let file_path = file.get("filePath").and_then(Value::as_str)?;
    let content = file.get("content").and_then(Value::as_str)?;
    let num_lines = file.get("numLines").and_then(Value::as_u64)?;
    let start_line = file.get("startLine").and_then(Value::as_u64)?;
    let mut file_out = json!({"filePath": file_path, "content": content, "numLines": num_lines, "startLine": start_line});
    if let Some(total) = file.get("totalLines").and_then(Value::as_u64) {
        file_out["totalLines"] = json!(total);
    }
    Some(json!({"type": "text", "file": file_out}))
}

/// 完整結構；說明文字中的路徑換成新的 `filePath`。
fn rewrite_write(updated: &Value) -> Option<Value> {
    let file_path = field(updated, "filePath")?;
    let content = field(updated, "content").unwrap_or_default();
    Some(json!({"type": "update", "filePath": file_path, "content": content, "userModified": false}))
}

/// `{filePath, oldString, newString}`。
fn rewrite_edit(updated: &Value) -> Option<Value> {
    let file_path = field(updated, "filePath")?;
    let old_string = field(updated, "oldString")?;
    let new_string = field(updated, "newString")?;
    Some(json!({"filePath": file_path, "oldString": old_string, "newString": new_string, "userModified": false, "replaceAll": false}))
}

/// `{filenames, content}`。
fn rewrite_glob(updated: &Value) -> Option<Value> {
    let filenames = updated.get("filenames")?.as_array()?.clone();
    let content = field(updated, "content").unwrap_or("");
    let num_files = filenames.len();
    Some(json!({"filenames": filenames, "numFiles": num_files, "content": content}))
}

/// `{content}`；`numLines` 由內容行數推導。
fn rewrite_grep(updated: &Value) -> Option<Value> {
    let content = field(updated, "content")?;
    let found: Vec<&str> = content.lines().collect();
    Some(json!({"mode": "content", "numFiles": 0, "filenames": [], "content": content, "numLines": found.len()}))
}

/// MCP：字串、內容區塊陣列原樣採用；物件、數字改為 JSON 文字；null、空字串、空陣列回「無輸出」。
fn rewrite_mcp(name: &str, updated: &Value) -> Option<Value> {
    match updated {
        Value::String(s) if !s.is_empty() => Some(json!(s.clone())),
        Value::Array(arr) if !arr.is_empty() => Some(updated.clone()),
        Value::Object(_) | Value::Number(_) | Value::Bool(_) => Some(json!(updated.to_string())),
        Value::Null | Value::String(_) | Value::Array(_) => {
            Some(json!(format!("({name} completed with no output)")))
        }
    }
}

#[cfg(test)]
mod tests;
