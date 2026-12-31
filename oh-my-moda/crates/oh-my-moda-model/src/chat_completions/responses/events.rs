//! OpenAI Responses API 串流片段 → Anthropic 格式事件。
//!
//! 欄位位置依 `event.response`（OpenAI 官方格式，見 `tests/fixtures/sa365/`）。
//! 推理摘要、文字、工具參數皆以 `*.delta` 逐段送出；`response.output_item.done`
//! 給出項目最終內容；`response.completed`/`response.incomplete`/`response.failed`
//! 視為結束。工具呼叫累積後在 `finish()` 送出，且只在 `completed` 時送。
//!
//! `feed` 僅依最上層 `type` 分派（不再用 `feed_response_wrapper`）：真實端點的
//! `response.completed` 可能帶完整 `output`，若也讀 `output` 會讓工具重複登記。

use crate::chat_completions::events::classify_error;
use crate::chat_completions::protocol::Decoder;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemKind {
    Message,
    Reasoning,
}

struct Item {
    output_index: i64,
    kind: ItemKind,
    block_index: i64,
    /// 推理區塊目前的 segment 索引；變化時補 `\n\n`。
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
    /// 工具呼叫，到達順序，在 `finish()` 送出。
    tools: Vec<ToolState>,
    outcome: Option<Outcome>,
    usage: Option<Value>,
    /// 出現過拒絕（停止原因為 refusal）。
    refused: bool,
    /// 各 output_index 已送出的 delta 位元組數（provider_items message.bytes 用）。
    sent_bytes: HashMap<i64, usize>,
    /// 已送出過文字的 output_index（避免 done 重複送）。
    text_emitted: Vec<i64>,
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
            tools: Vec::new(),
            outcome: None,
            usage: None,
            refused: false,
            sent_bytes: HashMap::new(),
            text_emitted: Vec::new(),
        }
    }
}

impl ResponsesStream {
    pub(crate) fn with_origin(mut self, origin: String) -> Self {
        self.origin = origin;
        self
    }

    fn close_current_block(&mut self, events: &mut Vec<Value>) {
        if let Some(item) = self.current.take() {
            events.push(json!({"type": "content_block_stop", "index": item.block_index}));
        }
    }

    /// 確保 `output_index` 的區塊已開啟；不同 output_index 或種別先關舊開新。
    fn ensure_block(&mut self, events: &mut Vec<Value>, output_index: i64, kind: ItemKind) {
        let need_new = match &self.current {
            Some(c) if c.output_index == output_index && c.kind == kind => false,
            _ => true,
        };
        if need_new {
            self.close_current_block(events);
            self.ensure_started(events);
            let block_index = self.next_block_index;
            self.next_block_index += 1;
            let content_block = match kind {
                ItemKind::Message => json!({"type": "text", "text": ""}),
                ItemKind::Reasoning => json!({"type": "thinking", "thinking": "", "signature": ""}),
            };
            events.push(json!({
                "type": "content_block_start",
                "index": block_index,
                "content_block": content_block
            }));
            self.current = Some(Item {
                output_index,
                kind,
                block_index,
                summary_index: None,
            });
        }
    }

    fn current_block_index(&self) -> i64 {
        self.current
            .as_ref()
            .map(|c| c.block_index)
            .unwrap_or(self.next_block_index)
    }

    /// 發 `message_start`，只發一次（須在每個內容區塊的第一個 `content_block_start`
    /// 之前發送，因此 `ensure_block` 與 `finish()` 都會呼叫）。
    fn ensure_started(&mut self, events: &mut Vec<Value>) {
        if self.message_started {
            return;
        }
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

    /// 處理帶 `response` 包裝的事件（整份 JSON 或 `response.*` 的 `response` 欄位），
    /// 只記 id/model/usage/outcome，**不讀 `output`**（避免 `response.completed` 帶完整
    /// output 時工具重複登記）。回傳 true 表示已處理。
    fn feed_response(&mut self, event: &Value, events: &mut Vec<Value>) -> bool {
        let resp = match event.get("response").and_then(Value::as_object) {
            Some(m) => m,
            None => return false,
        };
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
        true
    }

    /// 錯誤事件：`error` 事件的 code、message 在事件最上層；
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

    fn stop_reason_str(&self) -> &'static str {
        if self.refused {
            return "refusal";
        }
        if let Some(Outcome::Incomplete(reason)) = &self.outcome {
            if reason == "max_output_tokens" {
                return "max_tokens";
            }
            if reason == "content_filter" {
                return "refusal";
            }
        }
        if !self.tools.is_empty() {
            return "tool_use";
        }
        match self.outcome {
            Some(Outcome::Completed) => "end_turn",
            _ => "other",
        }
    }

    /// 處理單一 `response.output_item.done` / 輸出陣列項目。
    fn process_output_item(&mut self, output_index: i64, item: &Value, events: &mut Vec<Value>) {
        match item.get("type").and_then(Value::as_str).unwrap_or("") {
            "message" => self.process_message_done(output_index, item, events),
            "function_call" => self.process_function_call_done(item),
            "reasoning" => self.process_reasoning_done(item, events),
            _ => {}
        }
    }

    /// message done：累計 sent_bytes，若尚未送過文字則以 done 的完整文字補送一段。
    fn process_message_done(
        &mut self,
        output_index: i64,
        item: &Value,
        events: &mut Vec<Value>,
    ) {
        let content = item.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut text = String::new();
        let mut phase = None;
        for part in &content {
            let ptype = part.get("type").and_then(Value::as_str);
            match ptype {
                Some("output_text") => {
                    if let Some(t) = part.get("text").and_then(Value::as_str) {
                        text.push_str(t);
                    }
                }
                Some("refusal") => {
                    self.refused = true;
                    if let Some(t) = part.get("refusal").and_then(Value::as_str) {
                        text.push_str(t);
                    }
                }
                _ => {}
            }
            if phase.is_none() {
                phase = part.get("phase").cloned();
            }
        }
        if phase.is_none() {
            phase = item.get("phase").cloned();
        }
        if let Some(p) = phase.as_ref() {
            self.provider_items.push(json!({"type": "message", "phase": p}));
        } else {
            self.provider_items.push(json!({"type": "message"}));
        }

        let mut sent = *self.sent_bytes.get(&output_index).unwrap_or(&0);
        if !text.is_empty() && sent == 0 && !self.text_emitted.contains(&output_index) {
            self.ensure_block(events, output_index, ItemKind::Message);
            sent = text.len();
            self.sent_bytes.insert(output_index, sent);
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
        }
        pi.insert("bytes".to_string(), json!(sent));
        self.provider_items.push(Value::Object(pi));
    }

    fn process_function_call_done(&mut self, item: &Value) {
        let call_id = item.get("call_id").and_then(Value::as_str).unwrap_or("").to_string();
        let name = item.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let args = item.get("arguments").and_then(Value::as_str).unwrap_or("").to_string();
        self.provider_items.push(json!({"type": "function_call", "call_id": call_id}));
        self.tools.push(ToolState { call_id, name, args });
    }

    fn process_reasoning_done(&mut self, item: &Value, events: &mut Vec<Value>) {
        // 推理項目原樣，不增刪任何欄位（含 encrypted_content）。
        self.provider_items.push(item.clone());
        // 只有 done、沒有 delta：把 summary[].text 以 \n\n 連接，補送成 thinking。
        let summary = item
            .get("summary")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| s.get("text").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join("\n\n")
            })
            .unwrap_or_default();
        if !summary.is_empty() {
            self.ensure_reasoning_block(-1, events);
            events.push(json!({
                "type": "content_block_delta",
                "index": self.current_block_index(),
                "delta": {"type": "thinking_delta", "thinking": summary}
            }));
        }
    }

    /// 確保開啟推理區塊（output_index 為 -1 表示推理項目 done）。
    fn ensure_reasoning_block(&mut self, output_index: i64, events: &mut Vec<Value>) {
        if self
            .current
            .as_ref()
            .map(|c| c.output_index == output_index && c.kind == ItemKind::Reasoning)
            .unwrap_or(false)
        {
            return;
        }
        // 推理與訊息不能共用同一個 block_index；若當前是訊息區塊先關閉。
        if self.current.as_ref().map(|c| c.kind == ItemKind::Message).unwrap_or(false) {
            self.close_current_block(events);
        }
        self.ensure_started(events);
        let block_index = self.next_block_index;
        self.next_block_index += 1;
        events.push(json!({
            "type": "content_block_start",
            "index": block_index,
            "content_block": {"type": "thinking", "thinking": "", "signature": ""}
        }));
        self.current = Some(Item {
            output_index,
            kind: ItemKind::Reasoning,
            block_index,
            summary_index: None,
        });
    }

    /// 推理 delta（`response.reasoning_summary_text.delta` 或 `response.reasoning_text.delta`）。
    fn feed_reasoning_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        let summary_index = event
            .get("summary_index")
            .and_then(Value::as_u64)
            .map(|n| n as usize);
        self.ensure_reasoning_block(output_index, events);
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
        if text.is_empty() {
            return;
        }
        events.push(json!({
            "type": "content_block_delta",
            "index": self.current_block_index(),
            "delta": {"type": "thinking_delta", "thinking": text}
        }));
    }

    fn feed_text_delta(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let delta = event.get("delta").and_then(Value::as_str).unwrap_or("");
        self.ensure_block(events, output_index, ItemKind::Message);
        *self.sent_bytes.entry(output_index).or_insert(0) += delta.len();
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
        self.ensure_block(events, output_index, ItemKind::Message);
        *self.sent_bytes.entry(output_index).or_insert(0) += delta.len();
        events.push(json!({
            "type": "content_block_delta",
            "index": self.current_block_index(),
            "delta": {"type": "text_delta", "text": delta}
        }));
    }

    fn feed_output_item_added(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let item = event.get("item").unwrap_or(event);
        let kind = match item.get("type").and_then(Value::as_str).unwrap_or("") {
            "reasoning" => ItemKind::Reasoning,
            "message" => ItemKind::Message,
            _ => return, // function_call 等不開內容區塊，於 finish() 送出
        };
        if self
            .current
            .as_ref()
            .map(|c| c.output_index != output_index || c.kind != kind)
            .unwrap_or(true)
        {
            self.close_current_block(events);
            self.current = None;
        }
        self.ensure_block(events, output_index, kind);
    }

    fn feed_output_item_done(&mut self, event: &Value, events: &mut Vec<Value>) {
        let output_index = event.get("output_index").and_then(Value::as_i64).unwrap_or(-1);
        let item = event.get("item").unwrap_or(event);
        self.process_output_item(output_index, item, events);
        if self
            .current
            .as_ref()
            .map(|c| c.output_index == output_index)
            .unwrap_or(false)
        {
            self.close_current_block(events);
        }
    }

    fn feed_completed(&mut self, event: &Value, events: &mut Vec<Value>) {
        self.feed_response(event, events);
    }

    fn feed_incomplete(&mut self, event: &Value, events: &mut Vec<Value>) {
        self.feed_response(event, events);
    }

    fn feed_failed(&mut self, event: &Value, events: &mut Vec<Value>) {
        self.outcome = Some(Outcome::Failed);
        if let Some(resp) = event.get("response").and_then(Value::as_object) {
            if let Some(err) = resp.get("error").filter(|e| !e.is_null()) {
                events.push(self.error_event(err));
            }
        }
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

        // 依最上層 type 分派。
        match event.get("type").and_then(Value::as_str).unwrap_or("") {
            "response.created" | "response.in_progress" => {
                if let Some(resp) = event.get("response").and_then(Value::as_object) {
                    self.started = true;
                    self.id = resp.get("id").and_then(Value::as_str).map(str::to_string);
                    self.model = resp.get("model").and_then(Value::as_str).unwrap_or("").to_string();
                }
            }
            "response.completed" => self.feed_completed(event, &mut events),
            "response.incomplete" => self.feed_incomplete(event, &mut events),
            "response.failed" => self.feed_failed(event, &mut events),
            "error" => {
                events.push(self.error_event(event));
                self.outcome = Some(Outcome::Failed);
            }
            "response.output_item.added" => self.feed_output_item_added(event, &mut events),
            "response.output_text.delta" => self.feed_text_delta(event, &mut events),
            "response.refusal.delta" => self.feed_refusal_delta(event, &mut events),
            "response.reasoning_summary_text.delta" | "response.reasoning_text.delta" => {
                self.feed_reasoning_delta(event, &mut events)
            }
            "response.function_call_arguments.delta" => {
                // 片段參數忽略：output_item.done 已有完整 arguments。
            }
            "response.output_item.done" => self.feed_output_item_done(event, &mut events),
            _ => {}
        }
        events
    }

    /// 串流結束時呼叫一次。未收到結束事件（斷線）回空陣列；
    /// `completed` 與 `incomplete` 共用同一段結尾（`message_delta` 含停止原因與用量，
    /// 再 `message_stop`），差別只有 `incomplete` 不送工具。
    fn finish(&mut self) -> Vec<Value> {
        if self.finished {
            return Vec::new();
        }
        self.finished = true;
        let mut events: Vec<Value> = Vec::new();

        match &self.outcome {
            None => return events, // 連線中斷，讓上層判斷（同 ChatStream::finish）
            Some(Outcome::Failed) => {
                self.close_current_block(&mut events);
                events.push(json!({"type": "message_stop"}));
                return events;
            }
            _ => {}
        }

        self.close_current_block(&mut events);
        self.ensure_started(&mut events);

        if matches!(self.outcome, Some(Outcome::Completed)) {
            // 工具呼叫，依到達順序送出（不排序）。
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

            // message_delta：停止原因與用量。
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
        } else {
            // incomplete：不送工具，只送停止原因與用量。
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
        let has_reasoning = self.provider_items.iter().any(|i| {
            i.get("type").and_then(Value::as_str) == Some("reasoning")
        });
        let has_phase_message = self.provider_items.iter().any(|i| {
            i.get("type").and_then(Value::as_str) == Some("message") && i.get("phase").is_some()
        });
        if !has_reasoning && !has_phase_message {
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

#[cfg(test)]
mod tests;
