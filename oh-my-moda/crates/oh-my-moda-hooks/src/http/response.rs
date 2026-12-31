//! 2xx 回應內容的處理（FR-305-04）：空內容或 JSON 物件，其他都是 hook 失敗。
use super::text::Secrets;
use crate::hook::{invalid_permission_decision, parse_pre_tool_use_deny};
use serde_json::Value;

/// 訊息中引用回應內容的字元上限。
const SNIPPET_CHARS: usize = 500;
/// 決策理由的字元上限；理由會送給模型。
const REASON_CHARS: usize = 10_000;

/// 回傳可交給 command hook 既有決策函式的 JSON 文字；空內容為空字串。
/// 不從文字中擷取 JSON：整份內容必須就是一個物件。
pub(super) fn interpret(body: &[u8], secrets: &Secrets) -> Result<String, String> {
    if body.trim_ascii().is_empty() {
        return Ok(String::new());
    }
    let Ok(mut value @ Value::Object(_)) = serde_json::from_slice::<Value>(body) else {
        let shown = secrets.clean(&String::from_utf8_lossy(body), SNIPPET_CHARS);
        return Err(format!("HTTP hook must return JSON, but got non-JSON response body: {shown}"));
    };
    for pointer in ["/reason", "/stopReason", "/hookSpecificOutput/permissionDecisionReason"] {
        if let Some(Value::String(reason)) = value.pointer_mut(pointer) {
            *reason = secrets.clean(reason, REASON_CHARS);
        }
    }
    // 過長的內容由接收端存檔，這裡不截斷。
    if let Some(Value::String(context)) = value.pointer_mut("/hookSpecificOutput/additionalContext") {
        *context = secrets.clean(context, usize::MAX);
    }
    let output = value.to_string();
    match schema_problem(&value, &output) {
        Some(problem) => {
            Err(format!("Hook JSON output validation failed — {}", secrets.clean(&problem, SNIPPET_CHARS)))
        }
        None => Ok(output),
    }
}

/// 只檢查 ommd 會採用的決策欄位。已經是有效的 deny 時不因其他欄位有誤而變成放行。
fn schema_problem(value: &Value, output: &str) -> Option<String> {
    if parse_pre_tool_use_deny(output).is_some() || value["decision"] == "block" {
        return None;
    }
    let present = |key: &str| value.get(key).filter(|v| !v.is_null());
    if present("hookSpecificOutput").is_some_and(|v| !v.is_object()) {
        return Some("hookSpecificOutput: expected an object".to_string());
    }
    if present("decision").is_some_and(|v| !matches!(v.as_str(), Some("approve" | "block"))) {
        return Some("decision: expected one of \"approve\"|\"block\"".to_string());
    }
    invalid_permission_decision(output)
}

#[cfg(test)]
mod tests;
