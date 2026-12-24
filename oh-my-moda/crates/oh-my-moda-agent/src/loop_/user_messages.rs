//! 一個回合的多則使用者訊息（D-198／REQ-308 FR-308-04）。
//!
//! 每則各為一筆 `HistoryEntry::User` 與一個 user `Generation`；相鄰的 user 訊息在組請求時
//! 合併成同一則訊息的多個文字區塊（`anthropic::translate_prompt`、`moda::prompt_messages`）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 回合開始：先放 `earlier_prompts`，再放 `prompt`，最後是引用的檔案內容（寫入會話，恢復後不重新讀檔）。
    pub(super) async fn start_user_turn(&mut self, messages: &mut Vec<Generation>, prompt: String) -> anyhow::Result<()> {
        let mut texts = std::mem::take(&mut self.earlier_prompts);
        texts.push(prompt);
        let attached = self.read_mentions(messages, &texts).await?;
        for text in texts {
            self.push_user_message(messages, text);
        }
        for text in attached {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
        Ok(())
    }

    /// 在對話結尾加入一則使用者訊息，並寫進會話紀錄。
    pub(super) fn push_user_message(&self, messages: &mut Vec<Generation>, text: String) {
        let entry = HistoryEntry::User { text };
        messages.push(entry.to_generation());
        self.record_history(entry);
    }
}
