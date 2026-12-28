//! D-217：讓回合被中斷後仍能補齊歷史的紀錄點。收尾本身在 `history::live_turn`。

use super::AgenticLoop;
use crate::live_reply;
use oh_my_moda_model::traits::{Generation, Model};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;

impl AgenticLoop {
    /// 呼叫單一模型一次，並記下已收到的內容；SA-012 事件 sink 註冊時由它接收事件，
    /// 否則由 `stream_status` 更新進度列。
    pub(super) async fn generate_once(
        &mut self,
        model: &Arc<dyn Model>,
        formatted_prompt: &str,
        tool_definitions: &[Value],
    ) -> Result<Generation, anyhow::Error> {
        let recorder = self.history_recorder.clone();
        // D-285：子代理的回覆不進主 TUI，與 `tool_events_visible` 一致。
        let live = self.tool_events_visible();
        live_reply::begin(live);
        let observe = |event: &Value| {
            live_reply::observe(live, event);
            if let Some(recorder) = &recorder {
                recorder.observe_reply(event);
            }
        };
        let tools = tool_definitions.to_vec();
        let started = Instant::now();
        let mut result = if let Some(sink) = self.event_sink.as_mut() {
            let session = self.event_model.is_some().then(|| self.session_id.clone()); // D-110：只有主對話會設 event_model
            let mut on_raw = |raw: Value| {
                observe(&raw);
                // 僅輸出 message_start 里程碑到 stream-json，讓讀端可看到
                // 重送後的新訊息開始（D-109／AC-168-36）。部分內容事件
                //（content_block_delta 等）不輸出，避免被放棄的文字殘留
                // 在 stdout。內部重送事件不得出現在 stream-json。
                if raw["type"].as_str() == Some("message_start") {
                    sink(json!({"type": "stream_event", "event": raw}));
                }
            };
            let request = model.generate_with_events(formatted_prompt, Some(tools), &mut on_raw);
            crate::retry_event::main_request(session, request).await
        } else {
            crate::stream_status::generate(model, formatted_prompt, tools, live, &observe).await
        };
        // D-081：將本次模型呼叫的 API 耗時寫入 usage，供 statusLine `total_api_duration_ms`
        // 與 transcript 使用；endpoint 未回報 usage 時亦建立一筆僅含 duration 的紀錄。
        if let Ok(ref mut generation) = result {
            let elapsed = started.elapsed().as_millis() as u64;
            if let Some(ref mut u) = generation.usage {
                u.api_duration_ms = elapsed;
            } else {
                generation.usage = Some(oh_my_moda_model::traits::Usage {
                    api_duration_ms: elapsed,
                    ..Default::default()
                });
            }
        }
        if let Some(recorder) = &recorder {
            recorder.reply_finished(result.as_ref().ok());
        }
        // A6：有保留內容時，end() 傳入保留的文字，避免畫面重複顯示。
        let preserved_text = result.as_ref().err().and_then(|e| {
            oh_my_moda_model::error::preserved_output_of(e).map(|g| g.text)
        });
        let end_text = result
            .as_ref()
            .ok()
            .map(|reply| reply.text.as_str())
            .or(preserved_text.as_deref());
        live_reply::end(live, end_text);
        result
    }

    /// 工具即將開始執行：之後被中斷時，結果要寫明可能已有部分作用。
    pub(super) fn mark_tool_started(&self) {
        if let Some(recorder) = &self.history_recorder {
            recorder.tool_started();
        }
    }
}

#[cfg(test)]
mod tests;
