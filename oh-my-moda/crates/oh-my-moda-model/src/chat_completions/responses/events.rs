//! OpenAI Responses API 串流片段 → Anthropic 格式事件。
//!
//! 項目以 `response.output_item.done` 的內容為準；工具呼叫累積後在
//! `finish()` 送出；`response.completed`/`response.incomplete` 視為完成。

use crate::chat_completions::events::classify_error;
use crate::chat_completions::protocol::Decoder;
use serde_json::{Map, Value, json};

/// 工具呼叫，保持到達順序；有 `index` 的以 index 排序後送出。
#[derive(Debug)]
struct ToolState {
    index: Option<i64>,
    id: String,
    name: String,
    args: String,
}

pub(crate) struct ResponsesStream {
    /// `<供應商 id>/<模型>`，用於建立 `provider_items`。
    origin: String,
    id: Option<String>,
    model: String,
    started: bool,
    finished: bool,
    /// 目前開著的單一區塊：索引與種類（"text"、"thinking"）。
    open_block: Option<(i64, String)>,
    next_block_index: i64,
    /// 工具呼叫，完成後在 `finish()` 送出。
    tools: Vec<ToolState>,
    finish_reason: Option<String>,
    usage: Option<Value>,
    /// 已收到 `response.completed` 或 `response.incomplete`。
    completed: bool,
    /// 未完成時的原因（`response.incomplete` 的 `incomplete_details.reason`）。
    incomplete_reason: Option<String>,
    /// provider_items 原始項目（依 `output_item.done` 順序）。
    provider_items: Vec<Value>,
    has_reasoning: bool,
    has_phase_message: bool,
}

impl Default for ResponsesStream {
    fn default() -> Self {
        Self {
            origin: String::new(),
            id: None,
            model: String::new(),
            started: false,
            finished: false,
            open_block: None,
            next_block_index: 0,
            tools: Vec::new(),
            finish_reason: None,
            usage: None,
            completed: false,
            incomplete_reason: None,
            provider_items: Vec::new(),
            has_reasoning: false,
            has_phase_message: false,
        }
    }
}

impl ResponsesStream {
    /// 設定來源（`provider_id/model`），供 `items()` 建立 `provider_items`。
    pub(crate) fn with_origin(mut self, origin: String) -> Self {
        self.origin = origin;
        self
    }

    /// 結束目前開著的區塊（若有），以新種類開新區塊，回傳新區塊的 index。
    /// 不同的文字/推理項目各開一個區塊（每次都關舊開新）。
    fn open_block_type(&mut self, events: &mut Vec<Value>, kind: &str, content_block: Value) -> i64 {
        if let Some((idx, _)) = self.open_block.take() {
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

    /// 處理單一 `output_item.done` 項目（來源為準）。
    fn process_output_item(&mut self, item: &Value, events: &mut Vec<Value>) {
        match item.get("type").and_then(Value::as_str).unwrap_or("") {
            "message" => {
                let content = item.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
                let mut text = String::new();
                for part in &content {
                    if part.get("type").and_then(Value::as_str) == Some("output_text") {
                        if let Some(t) = part.get("text").and_then(Value::as_str) {
                            text.push_str(t);
                        }
                    }
                }
                if !text.is_empty() {
                    let index = self.open_block_type(
                        events,
                        "text",
                        json!({"type": "text", "text": ""}),
                    );
                    events.push(json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "text_delta", "text": text}
                    }));
                }
                // 記錄 provider_items 訊息項目
                let phase = item.get("phase").cloned();
                let bytes = text.len();
                let mut pi = Map::new();
                pi.insert("type".to_string(), json!("message"));
                if let Some(p) = phase {
                    pi.insert("phase".to_string(), p);
                    self.has_phase_message = true;
                }
                pi.insert("bytes".to_string(), json!(bytes));
                self.provider_items.push(Value::Object(pi));
            }
            "function_call" => {
                let id = item.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                let name = item.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let args = item.get("arguments").cloned().unwrap_or(json!("{}"));
                self.provider_items.push(json!({"type": "function_call", "call_id": id}));
                self.tools.push(ToolState {
                    index: None,
                    id,
                    name,
                    args: args.to_string(),
                });
            }
            "reasoning" => {
                self.has_reasoning = true;
                // 推理項目原樣
                self.provider_items.push(item.clone());
                // 摘要：字串或陣列（多段以空行相接）
                let summary = match item.get("summary") {
                    Some(Value::Array(parts)) => parts
                        .iter()
                        .filter_map(|p| p.get("text").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("\n\n"),
                    Some(Value::String(s)) => s.to_string(),
                    _ => String::new(),
                };
                if !summary.is_empty() {
                    let index = self.open_block_type(
                        events,
                        "thinking",
                        json!({"type": "thinking", "thinking": "", "signature": ""}),
                    );
                    events.push(json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "thinking_delta", "thinking": summary}
                    }));
                }
            }
            "refusal" => {
                let text = item
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if !text.is_empty() {
                    let index = self.open_block_type(
                        events,
                        "text",
                        json!({"type": "text", "text": ""}),
                    );
                    events.push(json!({
                        "type": "content_block_delta",
                        "index": index,
                        "delta": {"type": "text_delta", "text": text}
                    }));
                }
                self.finish_reason = Some("refusal".to_string());
            }
            _ => {}
        }
    }
}

impl ResponsesStream {
    /// 停止原因對應。
    fn stop_reason_str(&self) -> &'static str {
        match self.finish_reason.as_deref() {
            Some("stop") => {
                if self.tools.is_empty() {
                    "end_turn"
                } else {
                    "tool_use"
                }
            }
            Some("length") => "max_tokens",
            Some("tool_calls") | Some("tool_use") => "tool_use",
            Some("content_filter") | Some("refusal") => "refusal",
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

impl Decoder for ResponsesStream {
    fn feed(&mut self, event: &Value) -> Vec<Value> {
        let mut events: Vec<Value> = Vec::new();

        // 最上層錯誤事件。
        if let Some(err) = event.get("error").filter(|e| !e.is_null()) {
            events.push(self.error_event(err));
            return events;
        }

        // 端點忽略 stream: true 而回整份 JSON（object == "response"）。
        if !self.started && event.get("object").and_then(Value::as_str) == Some("response") {
            self.started = true;
            self.id = event.get("id").and_then(Value::as_str).map(str::to_string);
            self.model = event.get("model").and_then(Value::as_str).unwrap_or("").to_string();
            if let Some(u) = event.get("usage") {
                if !u.is_null() {
                    self.usage = Some(u.clone());
                }
            }
            if let Some(output) = event.get("output").and_then(Value::as_array) {
                for item in output {
                    self.process_output_item(item, &mut events);
                }
            }
            if let Some(status) = event.get("status").and_then(Value::as_str) {
                self.completed = true;
                self.finish_reason = Some(status.to_string());
            }
            return events;
        }

        if self.finished {
            return events;
        }

        if !self.started {
            self.started = true;
            self.id = event.get("id").and_then(Value::as_str).map(str::to_string);
            self.model = event.get("model").and_then(Value::as_str).unwrap_or("").to_string();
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

        match event.get("type").and_then(Value::as_str).unwrap_or("") {
            "response.created" | "response.in_progress" => {}
            "response.output_item.done" => {
                self.process_output_item(event.get("item").unwrap_or(event), &mut events);
            }
            "response.completed" => {
                self.completed = true;
                self.finish_reason = event
                    .get("status")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or(Some("completed".to_string()));
                if let Some(u) = event.get("usage") {
                    if !u.is_null() {
                        self.usage = Some(u.clone());
                    }
                }
            }
            "response.incomplete" => {
                self.completed = true;
                self.incomplete_reason = event
                    .get("incomplete_details")
                    .and_then(|d| d.get("reason").and_then(Value::as_str))
                    .map(str::to_string);
                self.finish_reason = self.incomplete_reason.clone();
            }
            "response.failed" => {
                let err = event
                    .get("response")
                    .and_then(|r| r.get("error"))
                    .unwrap_or(event);
                if !err.is_null() {
                    events.push(self.error_event(err));
                }
                self.completed = true;
            }
            _ => {}
        }

        events
    }

    /// 串流結束時呼叫一次。工具呼叫在此送出。
    fn finish(&mut self) -> Vec<Value> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        let mut events: Vec<Value> = Vec::new();

        if let Some((idx, _)) = self.open_block.take() {
            events.push(json!({"type": "content_block_stop", "index": idx}));
        }

        // 工具呼叫依 index 排序；沒有 index 的保持到達順序。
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
        let mut delta = Map::new();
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

    fn is_complete(&self) -> bool {
        self.completed
    }

    fn hit_length_limit(&self) -> bool {
        self.incomplete_reason.as_deref() == Some("max_output_tokens")
    }

    fn items(&mut self) -> Vec<Value> {
        // 只有收到 completed/incomplete 才回傳。
        if !self.completed {
            return Vec::new();
        }
        // 其中要有 reasoning 項目或帶 phase 的訊息，否則回空。
        if !self.has_reasoning && !self.has_phase_message {
            return Vec::new();
        }
        vec![json!({
            "type": "provider_items",
            "origin": self.origin,
            "items": self.provider_items,
        })]
    }
}

/// 組裝 message_delta.usage（Responses `response.usage` 格式）。
fn build_usage(u: &Value) -> Value {
    let mut usage = Map::new();
    let input = u.get("input_tokens").and_then(Value::as_u64).unwrap_or(0);
    let details = u.get("input_tokens_details");
    let cached = details.and_then(|d| d.get("cached_tokens").and_then(Value::as_u64)).unwrap_or(0);
    let cache_write = details.and_then(|d| d.get("cache_write_tokens").and_then(Value::as_u64)).unwrap_or(0);
    usage.insert("input_tokens".to_string(), json!(input.saturating_sub(cached).saturating_sub(cache_write)));
    if cached > 0 {
        usage.insert("cache_read_input_tokens".to_string(), json!(cached));
    }
    if cache_write > 0 {
        usage.insert("cache_creation_input_tokens".to_string(), json!(cache_write));
    }
    let ttl_12h = details
        .and_then(|d| d.get("cache_write_tokens_details"))
        .and_then(|d| d.get("ttl_12h_tokens").and_then(Value::as_u64))
        .unwrap_or(0);
    let ephemeral_1h = ttl_12h;
    let ephemeral_5m = cache_write.saturating_sub(ttl_12h);
    if ephemeral_1h > 0 || ephemeral_5m > 0 {
        let mut cc = Map::new();
        if ephemeral_1h > 0 {
            cc.insert("ephemeral_1h_input_tokens".to_string(), json!(ephemeral_1h));
        }
        if ephemeral_5m > 0 {
            cc.insert("ephemeral_5m_input_tokens".to_string(), json!(ephemeral_5m));
        }
        usage.insert("cache_creation".to_string(), json!(cc));
    }
    if let Some(o) = u.get("output_tokens") {
        usage.insert("output_tokens".to_string(), o.clone());
    }
    Value::Object(usage)
}

