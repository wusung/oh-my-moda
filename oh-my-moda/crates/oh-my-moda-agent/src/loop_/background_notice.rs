//! 背景任務完成通知注入（SA-191；lead 裁導 A）。
//!
//! `push_background_notices` 會在每一回合送請求前，把主對話已結束／已停止
//! 的背景任務以 `<task-notification>` 放進 `messages`，並同步寫進會話紀錄
//!（`HistoryEntry::Injected`），寫法同 `user_messages.rs` 的 `attached`。
//! 取代舊的 `inject_stopped_background_messages`（只處理 Stopped、不寫紀錄）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use crate::tool::bash::tasks::{self, Starter};
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 把主對話已完成／已停止的背景任務通知放進 `messages` 並記入歷史。
    /// 每則以 `HistoryEntry::Injected` 同時放進 `messages` 與 `record_history`。
    pub(super) fn push_background_notices(&self, messages: &mut Vec<Generation>) {
        let finished = tasks::take_finished(Starter::Main);
        for entry in finished {
            if entry.detached {
                continue;
            }
            let text = tasks::notification_text(&entry);
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}
