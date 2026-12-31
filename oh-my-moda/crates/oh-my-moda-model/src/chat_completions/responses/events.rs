//! OpenAI Responses API 串流片段 → Anthropic 格式事件。
//!
//! 欄位位置依 `event.response`（OpenAI 官方格式，見 `/tmp/lead-365r2/samples/`）。
//! 推理摘要、文字、工具參數皆以 `*.delta` 逐段送出；`response.output_item.done`
//! 給出項目最終內容；`response.completed`/`response.incomplete`/`response.failed`
//! 視為結束。工具呼叫累積後在 `finish()` 送出，且只在 `completed` 時送。

use crate::chat_completions::events::classify_error;
use crate::chat_completions::protocol::Decoder;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemKind {
    Message,
    Reasoning,
    Other, // function_call 等不開內容區塊，於 finish() 送出
}

struct Item {
    /// OpenAI `output_index`，用於把 delta/done 對到正確的區塊。
    output_index: i64,
    kind: ItemKind,
    /// Anthropic 內容區塊索引。
    block_index: i64,
    /// 該區塊已送出的 delta 位元組數（ProviderItems message.bytes 用）。
    sent_bytes: usize,
    /// 推理摘要目前的 segment 索引；變化時補 `\n\n`（第一段不補）。
    summary_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    Completed,
    Incomplete(String),
    Failed,
}

struct ToolState {
    call_id: String,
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
    /// 已發 `message_start`。
    message_started: bool,
    /// 目前開著的單一區塊。
    current: Option<Item>,
    /// 下一個 Anthropic 內容區塊索引。
    next_block_index: i64,
    /// 已收到 `response.output_item.done` 的 provider_items 原始項目。
    provider_items: Vec<Value>,
    /// 已送出文字 delta 的 OpenAI output_index（避免 done 重複送）。
    text_emitted: Vec<i64>,
    /// 工具呼叫，到達順序，在 `finish()` 送出。
    tools: Vec<ToolState>,
    outcome: Option<Outcome>,
    usage: Option<Value>,
    has_reasoning: bool,
    has_phase_message: bool,
    /// 出現過拒絕（停止原因為 refusal）。
    refused: bool,
}

impl Default for ResponsesStream {
    fn default() -> Self {
        Self {
            origin: String::new(),
            id: None,
            model: String::new(),
            started: false,
            finished: false,
            message_started: false,
            current: None,
            next_block_index: 0,
            provider_items: Vec::new(),
            text_emitted: Vec::new(),
            tools: Vec::new(),
            outcome: None,
            usage: None,
            has_reasoning: false,
            has_phase_message: false,
            refused: false,
        }
    }
}

impl ResponsesStream {
    /// 設定來源（`provider_id/model`），供 `items()` 建立 `provider_items`。
    pub(crate) fn with_origin(mut self, origin: String) -> Self {
        self.origin = origin;
        self
    }

    /// 結束目前開著的區塊，發 `content_block_stop`。
    fn close_block(&mut self, events: &mut Vec<Value>) {
        if let Some(item) = self.current.take() {
            events.push(json!({"type": "content_block_stop", "index": item.block_index}));
        }
    }

    /// 確保 `output_index` 的區塊已開啟（不同 output_index 或種別先關舊開新）。
    fn ensure_block(&mut self, events: &mut Vec<Value>, output_index: i64, kind: ItemKind) {
        match &self.current {
            Some(c) if c.output_index == output_index && c.kind == kind => {}
            _ => {
                self.close_block(events);
                let block_index = self.next_block_index;
                self.next_block_index += 1;
                let content_block = match kind {
                    ItemKind::Message => json!({"type": "text", "text": ""}),
                    ItemKind::Reasoning => json!({"type": "thinking", "thinking": "", "signature": ""}),
                };
                if !self.message_started {
                    self.message_started = true;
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
                events.push(json!({
                    "type": "content_block_start",
                    "index": block_index,
                    "content_block": content_block
                }));
                self.current = Some(Item {
                    output_index,
                    kind,
                    block_index,
                    sent_bytes: 0,
                    summary_index: None,
                });
            }
        }
    }

    /// 目前開著區塊的 Anthropic 索引。
    fn current_block_index(&self) -> i64 {
        self.current.map(|c| c.block_index).unwrap_or(self.next_block_index)
    }

    /// 處理單一 `response.output_item.done` / 輸出陣列項目。
    ///
    /// `output_index` 為 OpenAI `output_index`（陣列項目用陣列位置）。
    /// 已送過文字 delta 的項目不重複送；done 只有文字、沒有 delta 時，以 done 的
    /// 完整文字補送一段。
    fn process_output_item(&mut self, output_index: i64, item: &Value, events: &mut Vec<Value>) {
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
                let phase = item.get("phase").cloned();
                // 已送出的位元組數：目前開著且相同 output_index 的訊息區塊。
                let mut sent = self
                    .current
                    .as_ref()
                    .filter(|c| c.output_index == output_index && matches!(c.kind, ItemKind::Message))
                    .map(|c| c.sent_bytes)
                    .unwrap_or(0);
                // done 只有文字、沒有過 delta：以 done 的完整文字補送一段。
                if !text.is_empty() && sent == 0 && !self.text_emitted.contains(&output_index) {
                    self.ensure_block(events, output_index, ItemKind::Message);
                    sent = text.len();
                    if let Some(c) = self.current.as_mut() {
                        c.sent_bytes = sent;
                    }
                    events.push(json!({
                        "type": "content_block_delta",
                        "index": self.current_block_index(),
                        "delta": {"type": "text_delta", "text": text}
                    }));
                    self.text_emitted.push(output_index);
                }
                // 記錄 provider_items 訊息項目（bytes = 實際送出的 delta 位元組數）。
                let mut pi = Map::new();
                pi.insert("type".to_string(), json!("message"));
                if let Some(p) = phase {
                    pi.insert("phase".to_string(), p);
                    self.has_phase_message = true;
                }
                pi.insert("bytes".to_string(), json!(sent));
                self.provider_items.push(Value::Object(pi));
            }
            "function_call" => {
                let call_id = item.get("call_id").and_then(Value::as_str).unwrap_or("").to_string();
                let name = item.get("name").and_then(Value::as_str).unwrap_or("").to_string();
                let args = item.get("arguments").and_then(Value::as_str).unwrap_or("").to_string();
                self.provider_items.push(json!({"type": "function_call", "call_id": call_id}));
                self.tools.push(ToolState { call_id, name, args });
            }
            "reasoning" => {
                self.has_reasoning = true;
                // 推理項目原樣，不增刪任何欄位（含 encrypted_content）。
                self.provider_items.push(item.clone());
            }
            _ => {}
        }
    }

    /// 停止原因對應（A2）。
    fn stop_reason_str(&self) -> &'static str {
        if self.refused {
            return "refusal";
        }
        if !self.tools.is_empty() {
            return "tool_use";
        }
        if let Some(Outcome::Incomplete(reason)) = &self.outcome {
            if reason == "max_output_tokens" {
                return "max_tokens";
            }
            if reason == "content_filter" {
                return "refusal";
            }
        }
        match self.outcome {
            Some(Outcome::Completed) => "end_turn",
            _ => "other",
        }
    }

    /// 錯誤事件（A9、A10）：code、message 在事件最上層；
    /// `server_error`→`api_error`、`rate_limit_exceeded`→`rate_limit_error`。
    fn error_event(&self, err: &Value) -> Value {
        let code = err.get("code").unwrap_or(&Value::Null);
        let message: String = err
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| err.to_string());
        let t = match code.as_str().unwrap_or("") {
            "server_error" => "api_error".to_string(),
            "rate_limit_exceeded" => "rate_limit_error".to_string(),
            _ => classify_error(code, "error"),
        };
        json!({"type": "error", "error": {"type": t, "message": message}})
    }
}

impl Decoder for ResponsesStream {
    fn feed(&mut self, event: &Value) -> Vec<Value> {
        let mut events: Vec<Value> = Vec::new();

        // 最上層錯誤事件（code、message 在事件最上層）。
        if let Some(err) = event.get("error").filter(|e| !e.is_null()) {
            events.push(self.error_event(err));
            return events;
        }

        if self.finished {
            return events;
        }

        // 帶 `response` 包裝的事件；或端點忽略 stream: true 回的整份 JSON。
        if self.feed_response_wrapper(event, &mut events) {
            return events;
        }

        self.feed_stream_event(event, &mut events);
        events
    }

    /// 處理帶 `response` 包裝的事件（欄位皆在 response 裡），或端點忽略
    /// `stream: true` 回的整份 JSON（最上層 `"object":"response"`）。
    /// 回傳 true 表示已處理，呼叫端可直接回傳。
    fn feed_response_wrapper(&mut self, event: &Value, events: &mut Vec<Value>) -> bool {
        let resp = event
            .get("response")
            .and_then(Value::as_object)
            .unwrap_or(event);
        if resp.get("object").and_then(Value::as_str) != Some("response")
            && resp.get("status").is_none()
            && resp.get("output").is_none()
            && resp.get("usage").is_none()
        {
            return false;
        }

        self.started = true;
        self.id = resp.get("id").and_then(Value::as_str).map(str::to_string);
        self.model = resp.get("model").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(u) = resp.get("usage") {
            if !u.is_null() {
                self.usage = Some(u.clone());
            }
        }
        match resp.get("status").and_then(Value::as_str) {
            Some("completed") => self.outcome = Some(Outcome::Completed),
            Some("incomplete") => {
                let reason = resp
                    .get("incomplete_details")
                    .and_then(|d| d.get("reason").and_then(Value::as_str))
                    .map(str::to_string)
                    .unwrap_or_default();
                self.outcome = Some(Outcome::Incomplete(reason));
            }
            Some("failed") => {
                self.outcome = Some(Outcome::Failed);
                if let Some(err) = resp.get("error").filter(|e| !e.is_null()) {
                    events.push(self.error_event(err));
                }
            }
            _ => {}
        }
        if let Some(output) = resp.get("output").and_then(Value::as_array) {
            for (i, item) in output.iter().enumerate() {
                self.process_output_item(i as i64, item, &mut events);
            }
        }
        true
    }

    /// 處理單一串流事件（`response.*` 類型）。
    fn feed_stream_event(&mut self, event: &Value, events: &mut Vec<Value>) {
        match event.get("type").and_then(Value::as_str).unwrap_or("") {
            "response.created" | "response.in_progress" => {}
            "response.output_item.added" => self.feed_output_item_added(event, events),
            "response.output_text.delta" => self.feed_text_delta(event, events),
            "response.refusal.delta" => self.feed_refusal_delta(event, events),
            "response.reasoning_summary_text.delta" => {
                self.feed_reasoning_delta(event, events)
            }
            "response.function_call_arguments.delta" => {
                self.feed_arguments_delta(event, events)
            }
            "response.output_item.done" => self.feed_output_item_done(event, events),
            "response.completed" => self.feed_completed(event, events),
            "response.incomplete" => self.feed_incomplete(event, events),
            "response.failed" => self.feed_failed(event, events),
            _ => {}
        }
    }

    fn feed_output_item_added(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let item = event.get("item").unwrap_or(event);
        let kind = match item.get("type").and_then(Value::as_str).unwrap_or("") {
            "reasoning" => ItemKind::Reasoning,
            "message" => ItemKind::Message,
            _ => ItemKind::Other,
        };
        if self.current.as_ref().map(|c| c.output_index != output_index).unwrap_or(true)
            || self.current.as_ref().map(|c| c.kind != kind).unwrap_or(false)
        {
            self.close_block(&mut events);
            self.current = None;
        }
        if matches!(kind, ItemKind::Message | ItemKind::Reasoning) {
            self.ensure_block(&mut events, output_index, kind);
        }
    }

    fn feed_text_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        self.ensure_block(&mut events, output_index, ItemKind::Message);
        if let Some(c) = self.current.as_mut() {
            c.sent_bytes += delta.len();
        }
        events.push(json!({
            "type": "content_block_delta",
            "index": self.current_block_index(),
            "delta": {"type": "text_delta", "text": delta}
        }));
        if !self.text_emitted.contains(&output_index) {
            self.text_emitted.push(output_index);
        }
    }

    fn feed_refusal_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        self.refused = true;
        self.ensure_block(&mut events, output_index, ItemKind::Message);
        if let Some(c) = self.current.as_mut() {
            c.sent_bytes += delta.len();
        }
        events.push(json!({
            "type": "content_block_delta",
            "index": self.current_block_index(),
            "delta": {"type": "text_delta", "text": delta}
        }));
    }

    fn feed_reasoning_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        let summary_index = event
            .get("summary_index")
            .and_then(Value::as_u64)
            .map(|n| n as usize);
        self.ensure_block(&mut events, output_index, ItemKind::Reasoning);
        let prev = self.current.as_ref().and_then(|c| c.summary_index);
        let need_newline = prev.is_some() && prev != summary_index;
        let text = if need_newline {
            format!("\n\n{delta}")
        } else {
            delta.to_string()
        };
        if let Some(c) = self.current.as_mut() {
            c.summary_index = summary_index;
        }
        events.push(json!({
            "type": "content_block_delta",
            "index": self.current_block_index(),
            "delta": {"type": "thinking_delta", "thinking": text}
        }));
    }

    fn feed_arguments_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let _output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        // 工具參數累積到尚未填入 args 的工具（由 output_item.done 的 call_id 配對）。
        if let Some(tool) = self.tools.iter_mut().find(|t| t.args.is_empty()) {
            tool.args.push_str(delta);
        }
        let _ = events;
    }

    fn feed_output_item_done(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let item = event.get("item").unwrap_or(event);
        // 先處理項目（讀取目前區塊的 sent_bytes），再關閉區塊。
        self.process_output_item(output_index, item, &mut events);
        if self.current.as_ref().map(|c| c.output_index == output_index).unwrap_or(false) {
            self.close_block(&mut events);
        }
    }

    fn feed_completed(&mut self, event: &Value, events: &mut Vec<Value>) {
        if let Some(resp) = event.get("response").and_then(Value::as_object) {
            self.outcome = Some(Outcome::Completed);
            if let Some(u) = resp.get("usage") {
                if !u.is_null() {
                    self.usage = Some(u.clone());
                }
            }
        }
    }

    fn feed_incomplete(&mut self, event: &Value, events: &mut Vec<Value>) {
        if let Some(resp) = event.get("response").and_then(Value::as_object) {
            let reason = resp
                .get("incomplete_details")
                .and_then(|d| d.get("reason").and_then(Value::as_str))
                .map(str::to_string)
                .unwrap_or_default();
            self.outcome = Some(Outcome::Incomplete(reason));
        }
    }

    fn feed_failed(&mut self, event: &Value, events: &mut Vec<Value>) {
        self.outcome = Some(Outcome::Failed);
        if let Some(resp) = event.get("response").and_then(Value::as_object) {
            if let Some(err) = resp.get("error").filter(|e| !e.is_null()) {
                events.push(self.error_event(err));
            }
        }
    }

    /// 串流結束時呼叫一次。未收到結束事件（斷線）回空陣列；
    /// `completed` 時送出工具呼叫與結尾。
    fn finish(&mut self) -> Vec<Value> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        let mut events: Vec<Value> = Vec::new();

        match &self.outcome {
            None => return events, // 連線中斷，讓上層判斷（同 ChatStream::finish）
            Some(Outcome::Failed) => {
                self.close_block(&mut events);
                events.push(json!({"type": "message_stop"}));
                return events;
            }
            _ => {}
        }

        self.close_block(&mut events);

        if matches!(self.outcome, Some(Outcome::Completed)) {
            // 工具呼叫，依到達順序送出（A14：不排序）。
            for (tool_pos, tool) in self.tools.iter().enumerate() {
                let index = self.next_block_index;
                self.next_block_index += 1;
                let tool_id = if tool.call_id.is_empty() {
                    format!("call_{}_{}", self.id.as_deref().unwrap_or(""), tool_pos)
                } else {
                    tool.call_id.clone()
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
        }

        events.push(json!({"type": "message_stop"}));
        events
    }

    fn is_complete(&self) -> bool {
        self.outcome.is_some()
    }

    fn hit_length_limit(&self) -> bool {
        matches!(&self.outcome, Some(Outcome::Incomplete(reason)) if reason == "max_output_tokens")
    }

    /// 只有收到 `response.completed` 才回傳，且其中要有 `reasoning` 項目或帶
    /// `phase` 的訊息，否則回空。
    fn items(&mut self) -> Vec<Value> {
        if !matches!(self.outcome, Some(Outcome::Completed)) {
            return Vec::new();
        }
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
