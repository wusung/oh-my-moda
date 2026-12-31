//! 摘要請求（REQ-310 FR-310-11、裁決 4）：沿用主請求的 system prompt、工具清單與歷史，最後加一則 user 訊息。
//! 回覆中的工具呼叫不執行，也不寫入紀錄或觸發 hook。手動與自動壓縮共用。

use super::generate::TurnFallback;
use super::AgenticLoop;
use crate::compact::SummaryRequest;
use crate::history::{estimate_tokens, HistoryEntry};
use oh_my_moda_model::traits::Generation;
use std::future::Future;

impl AgenticLoop {
    /// 摘要與自動壓縮的基底估算：system prompt 與工具定義（不屬於歷史；REQ-310 FR-310-05）。
    pub(crate) fn compaction_base_tokens(&self) -> u64 {
        let system = self.system_text().map_or(0, |s| estimate_tokens(&s));
        let tools = serde_json::to_string(&self.tool_definitions()).map_or(0, |s| estimate_tokens(&s));
        let reminder = self.context_reminder_text().map_or(0, |s| estimate_tokens(&s));
        system + tools + reminder
    }

    /// 送出摘要請求。歷史由 `entries` 傳入，不改 `self.history`、`skill_launches`、`LoopGuard`、
    /// `pending_tool_call_ids` 與 `turn_fallback`。請求前清掉的 recorder、event sink 與 render 旗標，
    /// 不論成功或失敗都還原（裁決 4：自動壓縮用的是執行中的迴圈）。
    pub(crate) async fn request_compaction(&mut self, entries: &[HistoryEntry], prompt: &str) -> Result<Generation, anyhow::Error> {
        // 摘要不即時顯示（REQ-310 畫面：只顯示 Compacting…／Compacted）；摘要回覆不得進 live_turn 或 stream-json。
        let saved_render = std::mem::replace(&mut self.render_tool_events, false);
        let saved_recorder = self.history_recorder.take();
        let saved_sink = self.event_sink.take();
        let result = self.summary_generation(entries, prompt).await;
        self.render_tool_events = saved_render;
        self.history_recorder = saved_recorder;
        self.event_sink = saved_sink;
        result
    }

    async fn summary_generation(&mut self, entries: &[HistoryEntry], prompt: &str) -> Result<Generation, anyhow::Error> {
        let mut messages: Vec<Generation> = Vec::with_capacity(entries.len() + 2);
        if let Some(system_prompt) = self.system_text() {
            messages.push(Generation {
                thinking: Vec::new(),
                usage: None,
                text: system_prompt,
                tool_calls: Vec::new(),
            });
        }
        messages.extend(entries.iter().map(HistoryEntry::to_generation));
        messages.push(Generation { thinking: Vec::new(), usage: None, text: prompt.to_string(), tool_calls: Vec::new() });
        let formatted = self.format_messages_for_openai(&messages);
        // NFR-310-02：與主請求相同，使用更新 MCP 後排序的工具清單。
        let tool_definitions = self.refreshed_tool_definitions().await;
        let mut turn = TurnFallback::for_summary();
        self.generate_with_fallback(&formatted, &tool_definitions, &mut turn).await
    }
}

impl SummaryRequest for AgenticLoop {
    fn request(&mut self, entries: &[HistoryEntry], prompt: &str) -> impl Future<Output = Result<Generation, anyhow::Error>> {
        self.request_compaction(entries, prompt)
    }
}
