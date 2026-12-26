//! 一個回合的多則使用者訊息（D-198／REQ-308 FR-308-04）。
//!
//! 每則各為一筆 `HistoryEntry::User` 與一個 user `Generation`；相鄰的 user 訊息在組請求時
//! 合併成同一則訊息的多個文字區塊（`anthropic::translate_prompt`、`moda::prompt_messages`）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use oh_my_moda_model::traits::Generation;
use std::sync::Arc;

/// 工作中送來的一般訊息來源（D-199／REQ-308 FR-308-10）。每次呼叫取走目前排隊的訊息，取走後不再回傳。
pub type MidTurnInbox = Arc<dyn Fn() -> Vec<String> + Send + Sync>;

/// FR-308-10：說明文字由 ommd 自訂，每則訊息各附一次。
const MID_TURN_NOTE: &str = "（以下是使用者在工作中送來的新訊息，請在繼續時處理）";

impl crate::agent::Agent {
    /// D-199：工具執行期間排入的一般訊息由 `inbox` 取得，在該批工具結束後送給模型（同一回合）。
    pub fn with_mid_turn_inbox(mut self, inbox: impl Fn() -> Vec<String> + Send + Sync + 'static) -> Self {
        self.mid_turn_inbox = Some(Arc::new(inbox));
        self
    }
}

impl AgenticLoop {
    /// 回合開始：先放 `earlier_prompts`，最後是 `prompt`。
    pub(super) fn start_user_turn(&mut self, messages: &mut Vec<Generation>, prompt: String) {
        for text in std::mem::take(&mut self.earlier_prompts) {
            self.push_user_message(messages, text);
        }
        self.push_user_message(messages, prompt);
    }

    /// 在對話結尾加入一則使用者訊息，並寫進會話紀錄。
    pub(super) fn push_user_message(&self, messages: &mut Vec<Generation>, text: String) {
        let entry = HistoryEntry::User { text };
        messages.push(entry.to_generation());
        self.record_history(entry);
    }

    /// D-199：一批工具全部結束後，把工作中排入的訊息接在工具結果之後，屬同一個回合。
    /// 多則訊息合併為單一 user 訊息，與工具結果併入同一則 user 請求（FR-308-10）；
    /// 訊息只進入對話，不參與權限判定（核准詢問在工具執行時已完成）。
    pub(super) fn push_mid_turn_messages(&self, messages: &mut Vec<Generation>) {
        let Some(inbox) = &self.mid_turn_inbox else { return };
        let texts: Vec<String> = inbox();
        if texts.is_empty() {
            return;
        }
        let combined = texts.join("\n");
        self.push_user_message(messages, format!("{MID_TURN_NOTE}\n{combined}"));
    }
}
