//! 壓縮的 stream-json 事件（REQ-310 FR-310-03、裁決 13）：手動（`-p "/compact"`）與自動共用同一組法。
//! 順序：`status: compacting` → `status: null` 加 `compact_result` → `compact_boundary` → 摘要訊息。

use serde_json::{json, Value};

/// 壓縮開始。
pub fn compacting(session_id: &str) -> Value {
    json!({"type": "system", "subtype": "status", "status": "compacting", "session_id": session_id})
}

/// 壓縮結果（`success` 或 `failed`）。
pub fn result(session_id: &str, success: bool) -> Value {
    let compact_result = if success { "success" } else { "failed" };
    json!({"type": "system", "subtype": "status", "status": null, "compact_result": compact_result, "session_id": session_id})
}

/// `compact_boundary`：`trigger` 為 `manual` 或 `auto`。
pub fn boundary(session_id: &str, trigger: &str, pre_tokens: u64, post_tokens: u64, duration_ms: u64) -> Value {
    json!({
        "type": "system",
        "subtype": "compact_boundary",
        "trigger": trigger,
        "pre_tokens": pre_tokens,
        "post_tokens": post_tokens,
        "duration_ms": duration_ms,
        "session_id": session_id,
    })
}

/// 摘要訊息（`isCompactSummary: true`）。
pub fn summary(session_id: &str, text: &str) -> Value {
    json!({
        "type": "user",
        "isCompactSummary": true,
        "session_id": session_id,
        "message": {"role": "user", "content": [{"type": "text", "text": text}]},
    })
}
