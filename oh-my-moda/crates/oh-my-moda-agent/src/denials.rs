//! 被拒絕的工具呼叫彙整（REQ-171 OQ-1）。
//!
//! `Denials` 預設不收集，僅在 `--output-format json|stream-json` 的
//! `PrintStats` 設定為 `recording()` 時啟用。複製出去的值共用同一份內容。

use oh_my_moda_model::traits::ToolCall;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// 拒絕的來源（REQ-171 OQ-1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Gate,
    Hook,
    User,
    Default,
}

impl Source {
    pub(super) fn as_str(&self) -> &'static str {
        match self {
            Source::Gate => "permission_gate",
            Source::Hook => "hook",
            Source::User => "user_prompt",
            Source::Default => "default_deny",
        }
    }
}

/// 一個回合中被拒絕的工具呼叫。預設不收集，複製出去的值共用同一份內容。
#[derive(Clone, Default)]
pub struct Denials(Option<Arc<Mutex<Vec<Value>>>>);

impl Denials {
    /// 開始收集的新清單。
    pub fn recording() -> Self {
        Self(Some(Arc::new(Mutex::new(Vec::new()))))
    }

    /// 是否正在收集。
    pub fn is_recording(&self) -> bool {
        self.0.is_some()
    }

    /// 新增一筆拒絕。沒有收集時不做任何事。
    pub fn add(&self, source: Source, call: &ToolCall) {
        let Some(inner) = &self.0 else { return };
        let mut list = inner.lock().unwrap_or_else(|e| e.into_inner());
        list.push(json!({
            "tool_name": call.name,
            "tool_use_id": call.id,
            "tool_input": tool_input_value(&call.args),
            "decision_reason_type": source.as_str(),
        }));
    }

    /// 列出所有拒絕。沒有收集時為空。
    pub fn list(&self) -> Vec<Value> {
        match &self.0 {
            Some(inner) => inner.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            None => Vec::new(),
        }
    }
}

/// `tool_input` 必須是物件：`args` 是物件就照用；是字串就解析成物件；都不是時用 `{}`。
fn tool_input_value(args: &Value) -> Value {
    let parsed = args.as_str().and_then(|s| serde_json::from_str::<Value>(s).ok());
    parsed.as_ref().or(Some(args)).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}))
}

#[cfg(test)]
mod tests;
