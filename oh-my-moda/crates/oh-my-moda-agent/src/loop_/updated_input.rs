//! PreToolUse hook 的 `updatedInput` 換成可執行的工具參數（D-196；REQ-004 FR-004-09）。

use crate::tool::Tool;
use jsonschema::error::ValidationErrorKind;
use oh_my_moda_hooks::claude_tool_name;
use oh_my_moda_hooks::hook::tool_input::from_claude_input;
use serde_json::Value;
use std::path::Path;

/// 整個取代原參數，`event` 是回傳它的 hook 事件：先換回工具的欄位名稱，再依工具 schema 驗證。`sent` 是送給 hook 的參數。
/// `Err` 為給模型的拒絕訊息；失敗時不得改用原參數執行。
pub(super) fn apply(event: &str, tool: &dyn Tool, name: &str, sent: &Value, updated: Value, cwd: &Path) -> Result<Value, String> {
    from_claude_input(name, sent, updated, cwd).and_then(|args| validated(&tool.input_schema(), args)).map_err(|why| {
        let tool = claude_tool_name(name);
        format!("{event} hook for {tool} returned updatedInput that failed schema validation: {why}")
    })
}

/// 參數是否符合工具的 schema；schema 本身不能用時視為符合。
pub(super) fn fits(schema: &Value, args: &Value) -> bool {
    jsonschema::validator_for(schema).is_err() || validated(schema, args.clone()).is_ok()
}

/// 通過驗證的參數；schema 不接受的多餘欄位移除，不算錯誤。
fn validated(schema: &Value, mut args: Value) -> Result<Value, String> {
    let validator = jsonschema::validator_for(schema).map_err(|e| format!("the tool schema cannot be used: {e}"))?;
    let extra: Vec<(String, String)> = validator
        .iter_errors(&args)
        .filter_map(|e| match e.kind() {
            ValidationErrorKind::AdditionalProperties { unexpected } => {
                let parent = e.instance_path().to_string();
                Some(unexpected.iter().map(|key| (parent.clone(), key.clone())).collect::<Vec<_>>())
            }
            _ => None,
        })
        .flatten()
        .collect();
    for (parent, key) in extra {
        if let Some(fields) = args.pointer_mut(&parent).and_then(Value::as_object_mut) {
            fields.remove(&key);
        }
    }
    let problems: Vec<String> = validator
        .iter_errors(&args)
        .map(|e| match e.instance_path().to_string() {
            path if path.is_empty() => e.to_string(),
            path => format!("{path}: {e}"),
        })
        .collect();
    if problems.is_empty() { Ok(args) } else { Err(problems.join("; ")) }
}

#[cfg(test)]
mod tests;
