//! 一個回合的多則使用者訊息（D-198／REQ-308 FR-308-04）。
//!
//! 每則各為一筆 `HistoryEntry::User` 與一個 user `Generation`；相鄰的 user 訊息在組請求時
//! 合併成同一則訊息的多個文字區塊（`anthropic::translate_prompt`、`moda::prompt_messages`）。

use super::AgenticLoop;
use super::UserMessage;
use crate::history::HistoryEntry;
use oh_my_moda_hooks::PromptContext;
use oh_my_moda_model::traits::Generation;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// 工作中送來的一般訊息來源（D-199／REQ-308 FR-308-10）。每次呼叫取走目前排隊的訊息，取走後不再回傳。
pub type MidTurnInbox = Arc<dyn Fn() -> InboxFuture + Send + Sync>;
/// 取件的結果；取件時會執行 `UserPromptSubmit` hook，所以是非同步。
pub type InboxFuture = Pin<Box<dyn Future<Output = Vec<UserMessage>> + Send>>;

/// FR-308-10：說明文字由 ommd 自訂，每則訊息各附一次。
pub(crate) const MID_TURN_NOTE: &str = "（以下是使用者在工作中送來的新訊息，請在繼續時處理）";

impl crate::agent::Agent {
    /// D-199：工具執行期間排入的一般訊息由 `inbox` 取得，在該批工具結束後送給模型（同一回合）。
    pub fn with_mid_turn_inbox(mut self, inbox: impl Fn() -> InboxFuture + Send + Sync + 'static) -> Self {
        self.prompt_inputs.inbox = Some(Arc::new(inbox));
        self
    }
}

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
        let contexts = std::mem::take(&mut self.prompt_contexts);
        self.push_prompt_contexts(messages, contexts);
        Ok(())
    }

    /// 在對話結尾加入一則使用者訊息，並寫進會話紀錄。
    pub(super) fn push_user_message(&self, messages: &mut Vec<Generation>, text: String) {
        let entry = HistoryEntry::User { text };
        messages.push(entry.to_generation());
        self.record_history(entry);
    }

    /// D-199：一批工具全部結束後，把工作中排入的訊息接在工具結果之後，屬同一個回合。
    /// 先寫入全部訊息，再寫入全部 hook 內容；訊息只進入對話，不參與權限判定（核准詢問在工具執行時已完成）。
    pub(super) async fn push_mid_turn_messages(&self, messages: &mut Vec<Generation>) {
        let Some(inbox) = &self.mid_turn_inbox else { return };
        let mut contexts: Vec<PromptContext> = Vec::new();
        for message in inbox().await {
            self.push_user_message(messages, format!("{MID_TURN_NOTE}\n{}", message.text));
            contexts.extend(message.contexts);
        }
        self.push_prompt_contexts(messages, contexts);
    }
}
