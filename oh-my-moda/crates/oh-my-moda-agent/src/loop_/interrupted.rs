//! D-217：讓回合被中斷後仍能補齊歷史的紀錄點。收尾本身在 `history::live_turn`。

use super::AgenticLoop;
use crate::live_reply;
use oh_my_moda_model::traits::{Generation, Model};
use serde_json::{json, Value};
use std::sync::Arc;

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
        let include_partial = self.include_partial_messages;
        let result = if let Some(sink) = self.event_sink.as_mut() {
            model
                .generate_with_events(formatted_prompt, Some(tools), &mut |raw| {
                    observe(&raw);
                    if include_partial {
                        sink(json!({"type": "stream_event", "event": raw}));
                    }
                })
                .await
        } else {
            crate::stream_status::generate(model, formatted_prompt, tools, live, &observe).await
        };
        if let Some(recorder) = &recorder {
            recorder.reply_finished(result.as_ref().ok());
        }
        live_reply::end(live, result.as_ref().ok().map(|reply| reply.text.as_str()));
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
