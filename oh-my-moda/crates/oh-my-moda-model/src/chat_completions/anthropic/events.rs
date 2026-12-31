//! Anthropic Messages 回應 → `SseAccumulator` 吃的事件。
//!
//! 串流事件原樣回傳；整份 JSON 展開成串流事件。回應不可信：區塊數與保存的 thinking
//! 有上限，超過時送出固定文字的 `error` 事件（不附回應內容，回應可能回送金鑰）。

use crate::chat_completions::protocol::Decoder;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// 單一回應的區塊上限；`index` 必須小於它。
const MAX_BLOCKS: u64 = 1024;
/// 保存的 thinking（文字＋簽章＋redacted）合計位元組上限。
const MAX_THINKING_BYTES: usize = 8 * 1024 * 1024;

const BAD_INDEX: &str = "回應的內容區塊索引缺少或超出上限";
const TOO_MUCH_THINKING: &str = "回應的 thinking 超過上限";
const BAD_CONTENT: &str = "回應的 content 不是陣列";

/// 可回送的區塊：有非空 `signature` 的 `thinking`，或有 `data` 的 `redacted_thinking`。
pub(super) fn is_sendable(block: &Value) -> bool {
    let filled = |key: &str| block[key].as_str().is_some_and(|s| !s.is_empty());
    match block["type"].as_str() {
        Some("thinking") => filled("signature"),
        Some("redacted_thinking") => filled("data"),
        _ => false,
    }
}

pub(crate) struct AnthropicStream {
    origin: String,
    /// index → thinking／redacted_thinking（保留收到的所有欄位）。
    blocks: BTreeMap<u64, Value>,
    thinking_bytes: usize,
    stop_reason: Option<String>,
    stopped: bool,
    /// 已超過上限：之後的事件全部丟棄。
    rejected: bool,
}

impl AnthropicStream {
    pub(crate) fn new(origin: &str) -> Self {
        Self {
            origin: origin.to_string(),
            blocks: BTreeMap::new(),
            thinking_bytes: 0,
            stop_reason: None,
            stopped: false,
            rejected: false,
        }
    }

    /// 已收到 `message_stop`：不必等連線關閉（D-244）。
    pub(crate) fn ended(&self) -> bool {
        self.stopped
    }

    fn observe(&mut self, event: &Value) -> Result<(), &'static str> {
        match event["type"].as_str() {
            Some("content_block_start") => {
                let index = index_of(event)?;
                let block = &event["content_block"];
                if matches!(block["type"].as_str(), Some("thinking" | "redacted_thinking")) {
                    let size = ["thinking", "signature", "data"].iter().filter_map(|k| block[*k].as_str()).map(str::len);
                    self.reserve(size.sum())?;
                    self.blocks.insert(index, block.clone());
                }
            }
            Some("content_block_delta") => {
                let index = index_of(event)?;
                self.append(index, &event["delta"])?;
            }
            Some("content_block_stop") => {
                index_of(event)?;
            }
            Some("message_delta") => {
                if let Some(reason) = event["delta"]["stop_reason"].as_str() {
                    self.stop_reason = Some(reason.to_string());
                }
            }
            Some("message_stop") => self.stopped = true,
            _ => {}
        }
        Ok(())
    }

    fn append(&mut self, index: u64, delta: &Value) -> Result<(), &'static str> {
        let key = match delta["type"].as_str() {
            Some("thinking_delta") => "thinking",
            Some("signature_delta") => "signature",
            _ => return Ok(()),
        };
        let Some(part) = delta[key].as_str() else {
            return Ok(());
        };
        if !self.blocks.get(&index).is_some_and(|b| b["type"] == "thinking") {
            return Ok(());
        }
        self.reserve(part.len())?;
        if let Some(block) = self.blocks.get_mut(&index) {
            match &mut block[key] {
                Value::String(text) => text.push_str(part),
                other => *other = Value::String(part.to_string()),
            }
        }
        Ok(())
    }

    fn reserve(&mut self, bytes: usize) -> Result<(), &'static str> {
        self.thinking_bytes = self.thinking_bytes.saturating_add(bytes);
        if self.thinking_bytes > MAX_THINKING_BYTES {
            return Err(TOO_MUCH_THINKING);
        }
        Ok(())
    }

    fn reject(&mut self, message: &str) -> Value {
        self.rejected = true;
        self.blocks.clear();
        json!({"type": "error", "error": {"type": "invalid_response", "message": message}})
    }
}

fn index_of(event: &Value) -> Result<u64, &'static str> {
    event["index"].as_u64().filter(|i| *i < MAX_BLOCKS).ok_or(BAD_INDEX)
}

/// 整份 `type:"message"` 本文展開成串流事件。
fn expand(message: &Value) -> Result<Vec<Value>, &'static str> {
    let content = message["content"].as_array().ok_or(BAD_CONTENT)?;
    if content.len() as u64 > MAX_BLOCKS {
        return Err(BAD_INDEX);
    }
    let usage = message.get("usage").cloned();
    let mut start = json!({"type": "message_start", "message": {
        "id": message["id"], "type": "message", "role": "assistant", "model": message["model"],
    }});
    let mut end = json!({"type": "message_delta", "delta": {"stop_reason": message["stop_reason"]}});
    if let Some(usage) = usage {
        start["message"]["usage"] = usage.clone();
        end["usage"] = usage;
    }
    let mut events = vec![start];
    for (index, block) in content.iter().enumerate() {
        expand_block(index, block, &mut events);
    }
    events.push(end);
    events.push(json!({"type": "message_stop"}));
    Ok(events)
}

/// 文字、工具參數、thinking 改由 delta 送出，畫面才收得到。
fn expand_block(index: usize, block: &Value, events: &mut Vec<Value>) {
    let mut start = block.clone();
    let mut deltas = Vec::new();
    let mut take = |key: &str, kind: &str| {
        if let Some(text) = block[key].as_str() {
            start[key] = json!("");
            deltas.push(json!({"type": kind, key: text}));
        }
    };
    match block["type"].as_str() {
        Some("text") => take("text", "text_delta"),
        Some("thinking") => {
            take("thinking", "thinking_delta");
            take("signature", "signature_delta");
        }
        Some("tool_use") => {
            if let Some(input) = block.get("input") {
                start["input"] = json!({});
                deltas.push(json!({"type": "input_json_delta", "partial_json": input.to_string()}));
            }
        }
        _ => {}
    }
    events.push(json!({"type": "content_block_start", "index": index, "content_block": start}));
    events.extend(deltas.into_iter().map(|d| json!({"type": "content_block_delta", "index": index, "delta": d})));
    events.push(json!({"type": "content_block_stop", "index": index}));
}

impl Decoder for AnthropicStream {
    fn feed(&mut self, event: &Value) -> Vec<Value> {
        if self.rejected {
            return Vec::new();
        }
        let events = if event["type"] == "message" {
            match expand(event) {
                Ok(events) => events,
                Err(message) => return vec![self.reject(message)],
            }
        } else {
            vec![event.clone()]
        };
        let mut out = Vec::with_capacity(events.len());
        for event in events {
            if let Err(message) = self.observe(&event) {
                out.push(self.reject(message));
                break;
            }
            out.push(event);
        }
        out
    }

    fn finish(&mut self) -> Vec<Value> {
        Vec::new()
    }

    fn is_complete(&self) -> bool {
        !self.rejected && (self.stopped || self.stop_reason.is_some())
    }

    /// `max_tokens` 一定有送，由 `SseAccumulator::finish` 處理。
    fn hit_length_limit(&self) -> bool {
        false
    }

    fn items(&mut self) -> Vec<Value> {
        if !self.is_complete() {
            return Vec::new();
        }
        let items: Vec<Value> = std::mem::take(&mut self.blocks).into_values().filter(is_sendable).collect();
        if items.is_empty() {
            return Vec::new();
        }
        vec![json!({"type": "provider_items", "origin": self.origin, "items": items})]
    }
}

#[cfg(test)]
mod tests;
