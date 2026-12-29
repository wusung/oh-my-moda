//! `/compact` 的摘要請求（REQ-310 FR-310-11）：沿用主請求的 system prompt、工具清單與歷史，
//! 最後加一則 user 訊息。回覆中的工具呼叫不執行，也不寫入紀錄或觸發 hook。

use super::generate::TurnFallback;
use super::AgenticLoop;
use crate::history::estimate_tokens;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 摘要與自動壓縮的基底估算：system prompt 與工具定義（不屬於歷史；REQ-310 FR-310-05）。
    pub(crate) fn compaction_base_tokens(&self) -> u64 {
        let system = self.system_prompt.as_deref().map_or(0, estimate_tokens);
        let tools = serde_json::to_string(&self.tool_definitions()).map_or(0, |s| estimate_tokens(&s));
        system + tools
    }

    pub(crate) async fn request_compaction(&mut self, prompt: &str) -> Result<Generation, anyhow::Error> {
        // 摘要不即時顯示（REQ-310 畫面：只顯示 Compacting…／Compacted）。
        // 清掉 recorder 與 event sink：摘要回覆不得進 live_turn，也不得進 stream-json。
        // 歷史紀錄由呼叫端在成功寫檔後才寫入。
        self.render_tool_events = false;
        self.history_recorder = None;
        self.event_sink = None;
        let mut messages: Vec<Generation> = Vec::with_capacity(self.history.len() + 2);
        if let Some(system_prompt) = &self.system_prompt {
            messages.push(Generation {
                thinking: Vec::new(),
                usage: None,
                text: system_prompt.clone(),
                tool_calls: Vec::new(),
            });
        }
        messages.extend(self.history.iter().cloned());
        messages.push(Generation { thinking: Vec::new(), usage: None, text: prompt.to_string(), tool_calls: Vec::new() });
        let formatted = self.format_messages_for_openai(&messages);
        // NFR-310-02：與主請求相同，使用更新 MCP 後排序的工具清單。
        let tool_definitions = self.refreshed_tool_definitions().await;
        let mut turn = TurnFallback::default();
        self.generate_with_fallback(&formatted, &tool_definitions, &mut turn).await
    }
}
