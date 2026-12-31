//! Chat Completions 串流片段 → Anthropic 格式事件。
//!
//! 純轉換，不送請求。`feed` 處理一個已解析的串流片段，回傳要送 sink
//! 的 Anthropic 格式事件；`finish` 產生結尾事件；`is_complete` 回是否
//! 已收到 `finish_reason`（之後才斷線不算失敗，既有的
//! `SseAccumulator::finish` 會回「串流中斷」錯誤）。

use crate::chat_completions::protocol::Decoder;
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct ChatStream {
    id: Option<String>,
    model: String,
    started: bool,
    finished: bool,
    /// 目前開著的單一區塊：索引與種類（"thinking"、"text"）。
    open_block: Option<(i64, String)>,
    next_block_index: i64,
    /// 工具區塊，保持到達順序；有 `index` 的以 index 排序後送出。
    tools: Vec<ToolState>,
    finish_reason: Option<String>,
    usage: Option<Value>,
}

#[derive(Debug)]
struct ToolState {
    index: Option<i64>,
    id: String,
    name: String,
    args: String,
}

impl ChatStream {
    /// 處理一個片段（已解析的 JSON），回傳要送出的事件。
    pub(crate) fn feed(&mut self, chunk: &Value) -> Vec<Value> {
        let mut events: Vec<Value> = Vec::new();

        if let Some(err) = chunk.get("error").filter(|e| !e.is_null()) {
            events.push(self.error_event(err));
            return events;
        }

        if self.finished {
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

        let choices = chunk.get("choices").and_then(Value::as_array);
        let (delta_source, from_message) = match choices {
            Some(c) if !c.is_empty() => {
                let first = &c[0];
                if first.get("delta").filter(|d| d.is_object()).is_some() {
                    (first.get("delta"), false)
                } else {
                    (first.get("message"), true)
                }
            }
            _ => (None, false),
        };

        if let Some(delta) = delta_source {
            self.accumulate_delta(delta, &mut events, from_message);
        }

        // finish_reason 在 choices[0]，不在 delta 裡面，也不在 chunk 最上層。
        if let Some(c) = choices {
            if !c.is_empty() {
                if let Some(fr) = c[0].get("finish_reason").and_then(Value::as_str) {
                    if !fr.is_empty() {
                        self.finish_reason = Some(fr.to_string());
                    }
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

    fn accumulate_delta(&mut self, delta: &Value, events: &mut Vec<Value>, from_message: bool) {
        // reasoning_content 優先，沒有才用 reasoning
        if let Some(reasoning) = reasoning_text(delta) {
            let index = self.open_block_type(
                events,
                "thinking",
                json!({"type": "thinking", "thinking": "", "signature": ""}),
            );
            events.push(json!({
                "type": "content_block_delta",
                "index": index,
                "delta": {"type": "thinking_delta", "thinking": reasoning}
            }));
        }

        // text 區塊補上 "text": ""
        if let Some(content) = text_content(delta) {
            if !content.is_empty() {
                let index = self.open_block_type(
                    events,
                    "text",
                    json!({"type": "text", "text": ""}),
                );
                events.push(json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "text_delta", "text": content}
                }));
            }
        }

        // tool_calls：第一個工具片段到達時，結束目前開著的區塊。
        if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
            if self.tools.is_empty() {
                if let Some((idx, _)) = self.open_block.take() {
                    events.push(json!({"type": "content_block_stop", "index": idx}));
                }
            }
            for call in calls {
                self.accumulate_tool(call, from_message);
            }
        }
    }

    /// 結束目前開著的區塊（若有），以新種類開新區塊，回傳新區塊的 index。
    /// 只有真的開新區塊時才送 content_block_start；同種類則不送。
    fn open_block_type(&mut self, events: &mut Vec<Value>, kind: &str, content_block: Value) -> i64 {
        if let Some((idx, cur_kind)) = self.open_block.take() {
            if cur_kind == kind {
                self.open_block = Some((idx, kind.to_string()));
                return idx;
            }
            // 種類改變：結束舊區塊
            events.push(json!({"type": "content_block_stop", "index": idx}));
        }
        let index = self.next_block_index;
        self.next_block_index += 1;
        self.open_block = Some((index, kind.to_string()));
        events.push(json!({
            "type": "content_block_start",
            "index": index,
            "content_block": content_block
        }));
        index
    }

    fn accumulate_tool(&mut self, call: &Value, from_message: bool) {
        let index_opt = call.get("index").and_then(Value::as_i64);
        let id = call.get("id").and_then(Value::as_str).unwrap_or("").to_string();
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

        // 來源是 message：每一項都是完整呼叫，一律新增，不接到前一筆
        if from_message {
            self.tools.push(ToolState { index: index_opt, id, name, args: args_str });
            return;
        }

        let pos = match index_opt {
            Some(i) => self.tools.iter().position(|t| t.index == Some(i)),
            None => {
                if !id.is_empty() {
                    self.tools.iter().position(|t| t.id == id)
                } else if !self.tools.is_empty() {
                    // 沒有 index 也沒有 id：接到最後一筆
                    Some(self.tools.len() - 1)
                } else {
                    None
                }
            }
        };

        match pos {
            Some(pos) => {
                let t = &mut self.tools[pos];
                if t.id.is_empty() && !id.is_empty() {
                    t.id = id.clone();
                }
                if t.name.is_empty() && !name.is_empty() {
                    t.name = name.clone();
                }
                t.args.push_str(&args_str);
            }
            None => {
                self.tools.push(ToolState { index: index_opt, id, name, args: args_str });
            }
        }
    }

    /// `[DONE]` 或連線結束時呼叫一次。沒收到 `finish_reason` 時回空陣列。
    /// 第二次呼叫回空陣列。
    pub(crate) fn finish(&mut self) -> Vec<Value> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        let mut events: Vec<Value> = Vec::new();
        if self.finish_reason.is_none() {
            return events;
        }

        // 結束開著的區塊
        if let Some((idx, _)) = self.open_block.take() {
            events.push(json!({"type": "content_block_stop", "index": idx}));
        }

        // 每個工具依 index 排序；沒有 index 的保持到達順序（排在有 index 的後面）
        let mut with_index: Vec<&ToolState> = self
            .tools
            .iter()
            .filter(|t| t.index.is_some())
            .collect();
        with_index.sort_by_key(|t| t.index.unwrap());
        let without_index: Vec<&ToolState> = self
            .tools
            .iter()
            .filter(|t| t.index.is_none())
            .collect();
        let ordered: Vec<&ToolState> = with_index
            .into_iter()
            .chain(without_index.into_iter())
            .collect();

        for (tool_pos, tool) in ordered.into_iter().enumerate() {
            let index = self.next_block_index;
            self.next_block_index += 1;
            // 整個串流都沒有工具 id 時用 call_<訊息 id>_<位置>
            let tool_id = if tool.id.is_empty() {
                format!("call_{}_{}", self.id.as_deref().unwrap_or(""), tool_pos)
            } else {
                tool.id.clone()
            };
            events.push(json!({
                "type": "content_block_start",
                "index": index,
                "content_block": {"type": "tool_use", "id": tool_id, "name": tool.name, "input": json!({})}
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

    /// 停止原因是 `length`：請求沒帶輸出上限時不可重試，回「供應商輸出上限」。
    pub(crate) fn hit_length_limit(&self) -> bool {
        self.finish_reason.as_deref() == Some("length")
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

    fn error_event(&self, err: &Value) -> Value {
        let etype = err
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let code = err.get("code").unwrap_or(&Value::Null);
        let message: String = err
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| err.to_string());
        let t = classify_error(code, &etype);
        json!({"type": "error", "error": {"type": t, "message": message}})
    }
}

impl Decoder for ChatStream {
    fn feed(&mut self, event: &Value) -> Vec<Value> {
        ChatStream::feed(self, event)
    }

    fn finish(&mut self) -> Vec<Value> {
        ChatStream::finish(self)
    }

    fn is_complete(&self) -> bool {
        ChatStream::is_complete(self)
    }

    fn hit_length_limit(&self) -> bool {
        ChatStream::hit_length_limit(self)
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
/// cache_read_input_tokens（cached > 0 時）、output_tokens（= completion_tokens）。
fn build_usage(u: &Value) -> Value {
    let mut usage = serde_json::Map::new();
    let prompt = u.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
    let cached = u
        .get("prompt_tokens_details")
        .and_then(|d| d.get("cached_tokens").and_then(Value::as_u64))
        .unwrap_or(0);
    usage.insert("input_tokens".to_string(), json!(prompt.saturating_sub(cached)));
    if cached > 0 {
        usage.insert("cache_read_input_tokens".to_string(), json!(cached));
    }
    if let Some(o) = u.get("completion_tokens") {
        usage.insert("output_tokens".to_string(), o.clone());
    }
    Value::Object(usage)
}

/// 依 code / type 分類錯誤類型。code 可能是數字或字串。
pub(crate) fn classify_error(code: &Value, etype: &str) -> String {
    let code_num: Option<u16> = code
        .as_str()
        .and_then(|s| s.parse().ok())
        .or_else(|| code.as_u64().and_then(|n| u16::try_from(n).ok()));
    match code_num {
        Some(529) => return "overloaded_error".to_string(),
        Some(n) if (500..=599).contains(&n) => return "api_error".to_string(),
        _ => {}
    }
    match etype {
        "server_error" | "internal_server_error" | "service_unavailable" => "api_error".to_string(),
        t if t.contains("overloaded") || t == "overloaded_error" => "overloaded_error".to_string(),
        "" => "api_error".to_string(),
        t => t.to_string(),
    }
}

#[cfg(test)]
mod tests;
