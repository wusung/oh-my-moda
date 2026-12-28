//! `/compact` 的摘要請求（REQ-310 FR-310-11）：沿用主請求的 system prompt、工具清單與歷史，
//! 最後加一則 user 訊息。回覆中的工具呼叫不執行，也不寫入紀錄或觸發 hook。

use super::generate::TurnFallback;
use super::AgenticLoop;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    pub(crate) async fn request_compaction(&mut self, prompt: &str) -> Result<Generation, anyhow::Error> {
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
        let tool_definitions = self.tool_definitions();
        let mut turn = TurnFallback::default();
        self.generate_with_fallback(&formatted, &tool_definitions, &mut turn).await
    }
}
