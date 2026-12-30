//! Chat Completions 串流片段 → Anthropic 格式事件。
//!
//! 純轉換，不送請求。`feed` 處理一個已解析的串流片段，回傳要送 sink
//! 的 Anthropic 格式事件；`finish` 產生結尾事件；`is_complete` 回是否
//! 已收到 `finish_reason`（之後才斷線不算失敗，既有的
//! `SseAccumulator::finish` 會回「串流中斷」錯誤）。

use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct ChatStream {
    id: Option<String>,
    model: String,
    started: bool,
    /// 目前開著的區塊索引（最多一個，文字或 thinking）。
    open_block: Option<i64>,
    thinking: Option<BlockState>,
    text: Option<BlockState>,
    /// 工具區塊，以片段中的 `index` 為 key。
    tools: BTreeMap<i64, ToolState>,
    next_tool_index: i64,
    tool_id_to_key: BTreeMap<String, i64>,
    next_block_index: i64,
    finish_reason: Option<String>,
    usage: Option<Value>,
}

#[derive(Default)]
struct BlockState {
    index: i64,
    started: bool,
    text: String,
}

struct ToolState {
    index: i64,
    id: String,
    name: String,
    args: String,
}

impl ChatStream {
    /// 處理一個片段（已解析的 JSON），回傳要送出的事件。
    pub(crate) fn feed(&mut self, chunk: &Value) -> Vec<Value> {
        let mut events: Vec<Value> = Vec::new();

        if let Some(err) = chunk.get("error") {
            events.push(self.error_event(err));
            return events;
        }

        if !self.started {
            self.started = true;
            self.id = chunk.get("id").and_then(Value::as_str).map(str::to_string);
            self.model = chunk
                .get("model")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            events.push(json!({
                "type": "message_start",
                "message": {
                    "id": self.id.as_deref().unwrap_or(""),
                    "type": "message",
                    "role": "assistant",
                    "model": self.model,
                    "content": []
                }
            }));
        }

        if let Some(delta) = self.delta_source(chunk) {
            // thinking：reasoning_content 優先，沒有才用 reasoning
            if let Some(reasoning) = reasoning_text(delta) {
                let index = self.open_thinking(&mut events);
                self.thinking.as_mut().unwrap().text.push_str(&reasoning);
                events.push(json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "thinking_delta", "thinking": reasoning}
                }));
            }

            // text
            if let Some(content) = text_content(delta) {
                if !content.is_empty() {
                    let index = self.open_text(&mut events);
                    self.text.as_mut().unwrap().text.push_str(&content);
                    events.push(json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "text_delta", "text": content}
                    }));
                }
            }

            // tool_calls：先存起來，不立即送出；第一個工具片段到達時結束開著的區塊
            if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
                if self.open_block.is_some() {
                    let idx = self.open_block.take().unwrap();
                    events.push(json!({"type": "content_block_stop", "index": idx}));
                }
                for call in calls {
                    self.accumulate_tool(call);
                }
            }

            // finish_reason：記下，不立即送出結尾事件
            if let Some(fr) = delta.get("finish_reason").and_then(Value::as_str) {
                if !fr.is_empty() {
                    self.finish_reason = Some(fr.to_string());
                }
            }
        }

        // usage：不是 null 就記下，以最後一次為準
        if let Some(u) = chunk.get("usage") {
            if !u.is_null() {
                self.usage = Some(u.clone());
            }
        }

        events
    }

    /// `[DONE]` 或連線結束時呼叫一次。沒收到 `finish_reason` 時回空陣列。
    pub(crate) fn finish(&mut self) -> Vec<Value> {
        let mut events: Vec<Value> = Vec::new();
        if self.finish_reason.is_none() {
            return events;
        }

        // 結束開著的區塊
        if let Some(idx) = self.open_block.take() {
            events.push(json!({"type": "content_block_stop", "index": idx}));
        }

        // 每個工具依 index 順序；區塊 index 從 0 連續編號
        for (_key, tool) in &self.tools {
            let index = self.next_block_index;
            self.next_block_index += 1;
            events.push(json!({
                "type": "content_block_start",
                "index": index,
                "content_block": {"type": "tool_use", "id": tool.id, "name": tool.name, "input": {}}
            }));
            if !tool.args.is_empty() {
                events.push(json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "input_json_delta", "partial_json": tool.args}
                }));
            }
            events.push(json!({"type": "content_block_stop", "index": index}));
        }

        // message_delta
        let mut delta = serde_json::Map::new();
        delta.insert("stop_reason".to_string(), json!(self.stop_reason_str()));
        let mut message_delta = json!({"type": "message_delta", "delta": Value::Object(delta)});
        if let Some(u) = &self.usage {
            let usage = build_usage(u);
            if !usage.as_object().map(|m| m.is_empty()).unwrap_or(true) {
                message_delta["usage"] = usage;
            }
        }
        events.push(message_delta);
        events.push(json!({"type": "message_stop"}));
        events
    }

    /// 已收到 `finish_reason`：之後才斷線不算失敗。
    pub(crate) fn is_complete(&self) -> bool {
        self.finish_reason.is_some()
    }

    fn delta_source<'a>(&self, chunk: &'a Value) -> Option<&'a Value> {
        let choices = chunk.get("choices").and_then(Value::as_array)?;
        if choices.is_empty() {
            return None;
        }
        let first = &choices[0];
        if let Some(delta) = first.get("delta") {
            if !delta.is_null() {
                return Some(delta);
            }
        }
        first.get("message")
    }

    fn open_thinking(&mut self, events: &mut Vec<Value>) -> i64 {
        if self.thinking.is_none() {
            self.close_open_block(events);
            let index = self.next_block_index;
            self.next_block_index += 1;
            self.thinking = Some(BlockState { index, started: true, text: String::new() });
            self.open_block = Some(index);
            events.push(json!({
                "type": "content_block_start",
                "index": index,
                "content_block": {"type": "thinking", "thinking": "", "signature": ""}
            }));
            index
        } else {
            self.open_block = Some(self.thinking.as_ref().unwrap().index);
            self.thinking.as_ref().unwrap().index
        }
    }

    fn open_text(&mut self, events: &mut Vec<Value>) -> i64 {
        if self.text.is_none() {
            self.close_open_block(events);
            let index = self.next_block_index;
            self.next_block_index += 1;
            self.text = Some(BlockState { index, started: true, text: String::new() });
            self.open_block = Some(index);
            events.push(json!({
                "type": "content_block_start",
                "index": index,
                "content_block": {"type": "text"}
            }));
            index
        } else {
            self.open_block = Some(self.text.as_ref().unwrap().index);
            self.text.as_ref().unwrap().index
        }
    }

    fn close_open_block(&mut self, events: &mut Vec<Value>) {
        if let Some(idx) = self.open_block.take() {
            events.push(json!({"type": "content_block_stop", "index": idx}));
        }
    }

    fn accumulate_tool(&mut self, call: &Value) {
        let index = call.get("index").and_then(Value::as_i64);
        let id = call.get("id").and_then(Value::as_str).unwrap_or("");
        let name = call
            .get("function")
            .and_then(|f| f.get("name").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let args_str = match call.get("function").and_then(|f| f.get("arguments")) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Object(_)) => call.get("function").unwrap().get("arguments").unwrap().to_string(),
            _ => String::new(),
        };

        let key = match index {
            Some(i) => i,
            None => {
                if !id.is_empty() {
                    if let Some(&k) = self.tool_id_to_key.get(id) {
                        k
                    } else {
                        let k = self.next_tool_index;
                        self.next_tool_index += 1;
                        self.tool_id_to_key.insert(id.to_string(), k);
                        k
                    }
                } else {
                    self.tools
                        .keys()
                        .last()
                        .copied()
                        .unwrap_or_else(|| {
                            let k = self.next_tool_index;
                            self.next_tool_index += 1;
                            k
                        })
                }
            }
        };

        let entry = self.tools.entry(key).or_insert_with(|| ToolState {
            index: key,
            id: id.to_string(),
            name: name.clone(),
            args: String::new(),
        });
        if entry.id.is_empty() && !id.is_empty() {
            entry.id = id.to_string();
        }
        if entry.name.is_empty() && !name.is_empty() {
            entry.name = name.clone();
        }
        entry.args.push_str(&args_str);
    }

    fn error_event(&self, err: &Value) -> Value {
        let etype = err
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let code = err.get("code").and_then(Value::as_str).unwrap_or("");
        let message: String = err
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| err.to_string());
        let t = if code == "5xx"
            || etype == "server_error"
            || etype == "internal_server_error"
            || etype == "service_unavailable"
            || etype == "529"
        {
            "api_error"
        } else if etype.contains("overloaded") || etype == "overloaded_error" {
            "overloaded_error"
        } else if etype.is_empty() {
            "api_error"
        } else {
            etype.as_str()
        };
        json!({"type": "error", "error": {"type": t, "message": message}})
    }

    fn stop_reason_str(&self) -> &str {
        match self.finish_reason.as_deref() {
            Some("stop") => {
                if self.tools.is_empty() {
                    "end_turn"
                } else {
                    "tool_use"
                }
            }
            Some("length") => "max_tokens",
            Some("tool_calls") => "tool_use",
            Some("content_filter") => "refusal",
            _ => "other",
        }
    }
}

/// 推理文字：`reasoning_content` 優先，沒有才用 `reasoning`。
fn reasoning_text(delta: &Value) -> Option<String> {
    ["reasoning_content", "reasoning"]
        .iter()
        .filter_map(|k| delta.get(k).and_then(Value::as_str))
        .find(|s| !s.is_empty())
        .map(str::to_string)
}

/// 文字內容。
fn text_content(delta: &Value) -> Option<String> {
    delta.get("content").and_then(Value::as_str).map(str::to_string)
}

/// 組裝 message_delta.usage：input_tokens = prompt_tokens - cached_tokens（最小 0）、
/// cache_read_input_tokens、output_tokens。
fn build_usage(u: &Value) -> Value {
    let mut usage = serde_json::Map::new();
    let prompt = u.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
    let cached = u.get("cached_tokens").and_then(Value::as_u64).unwrap_or(0);
    usage.insert("input_tokens".to_string(), json!(prompt.saturating_sub(cached)));
    if let Some(cr) = u.get("cache_read_input_tokens") {
        usage.insert("cache_read_input_tokens".to_string(), cr.clone());
    }
    if let Some(o) = u.get("output_tokens") {
        usage.insert("output_tokens".to_string(), o.clone());
    }
    Value::Object(usage)
}

#[cfg(test)]
mod tests;
