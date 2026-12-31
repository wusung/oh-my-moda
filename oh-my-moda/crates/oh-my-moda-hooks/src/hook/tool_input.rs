//! 檔案工具的路徑欄位與 Claude Code 互轉（D-183）。
//!
//! ommd 的 Read、Write、Edit 用 `path`，Claude Code 用一律為絕對路徑的 `file_path`。
//! PreToolUse hook 與 `--permission-prompt-tool` 共用這裡的轉換；送給模型的 schema 與
//! 工具收到的參數不變。`path` 只為相容既有腳本保留一版。

use oh_my_moda_config::path_rules::normalize;
use oh_my_moda_config::tool_names::canonical;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// 需要轉換的工具（Claude Code 名稱）。Grep、Glob 的 `path` 在 Claude Code 同名，不轉換。
const FILE_TOOLS: [&str; 3] = ["Edit", "Read", "Write"];

/// 送給 hook 與核准工具的輸入：檔案工具加上絕對路徑的 `file_path`，其餘原樣。
/// `file_path` 取自工具實際使用的 `path`，模型自帶的 `file_path` 不可信。
pub fn to_claude_input(tool_name: &str, args: &Value, cwd: &Path) -> Value {
    to_claude_input_at(tool_name, args, cwd, home().as_deref())
}

/// 把核准工具回傳的 `updatedInput` 換回工具參數；`original` 是模型送的參數。
/// `Err` 為拒絕原因。
pub fn from_claude_input(tool_name: &str, original: &Value, updated: Value, cwd: &Path) -> Result<Value, String> {
    from_claude_input_at(tool_name, original, updated, cwd, home().as_deref())
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn is_file_tool(tool_name: &str) -> bool {
    FILE_TOOLS.contains(&super::claude_tool_name(tool_name).as_str())
}

/// 字面正規化的絕對路徑，與工具實際開檔的路徑同一套規則（D-148）；不解析符號連結，不要求檔案存在。
fn absolute(path: &str, cwd: &Path, home: Option<&Path>) -> String {
    normalize::absolute(path, cwd, home).to_string_lossy().into_owned()
}

fn to_claude_input_at(tool_name: &str, args: &Value, cwd: &Path, home: Option<&Path>) -> Value {
    let mut input = args.clone();
    // 決策 9：hook 的 tool_input.notebook_path 是絕對路徑，不加 file_path。
    // 工具本身不看 path / file_path，模型多帶的假路徑要移除，避免檢查 hook 看錯檔案。
    if canonical(tool_name) == "notebookedit" {
        if let (Some(path), Some(fields)) = (args.get("notebook_path").and_then(Value::as_str), input.as_object_mut()) {
            fields.insert("notebook_path".to_string(), json!(absolute(path, cwd, home)));
            fields.remove("file_path");
            fields.remove("path");
        }
        return input;
    }
    if !is_file_tool(tool_name) {
        return input;
    }
    let used = args.get("path").or_else(|| args.get("file_path")).and_then(Value::as_str);
    if let (Some(path), Some(fields)) = (used, input.as_object_mut()) {
        fields.insert("file_path".to_string(), json!(absolute(path, cwd, home)));
    }
    input
}

/// 只有一個欄位有改動時以它為準；都沒改時沿用原本的 `path`；都改且指向不同檔案時拒絕。
/// 回傳中缺少的欄位視為沒改。
fn from_claude_input_at(
    tool_name: &str,
    original: &Value,
    mut updated: Value,
    cwd: &Path,
    home: Option<&Path>,
) -> Result<Value, String> {
    let Some(fields) = updated.as_object_mut().filter(|_| is_file_tool(tool_name)) else {
        return Ok(updated);
    };
    let Some(returned) = fields.remove("file_path") else {
        return Ok(updated);
    };
    let Value::String(returned) = returned else {
        return Err("updatedInput.file_path must be a string".to_string());
    };
    let returned = absolute(&returned, cwd, home);
    let sent = to_claude_input_at(tool_name, original, cwd, home);
    let path_changed = fields.get("path").is_some_and(|p| original.get("path") != Some(p));
    if sent.get("file_path").and_then(Value::as_str) == Some(returned.as_str()) {
        if let Some(path) = original.get("path").filter(|_| !path_changed) {
            fields.insert("path".to_string(), path.clone());
        }
        return Ok(updated);
    }
    if path_changed {
        let path = fields.get("path").and_then(Value::as_str).unwrap_or_default();
        if absolute(path, cwd, home) != returned {
            return Err(format!(
                "updatedInput changed both path ({path}) and file_path ({returned}) to different files; change only one of them"
            ));
        }
    }
    fields.insert("path".to_string(), Value::String(returned));
    Ok(updated)
}

#[cfg(test)]
mod tests;
