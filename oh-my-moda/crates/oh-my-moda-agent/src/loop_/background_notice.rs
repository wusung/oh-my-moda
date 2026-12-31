//! 每次請求之前附上已結束的背景命令（REQ-191 FR-191-13）。

use super::AgenticLoop;
use crate::history::HistoryEntry;
use crate::tool::bash::tasks::{current_starter, take_for_model};
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 只取目前啟動者的命令：子代理的迴圈不會取走主對話的通知。寫入會話紀錄，之後的請求仍看得到。
    pub(super) fn push_background_notices(&self, messages: &mut Vec<Generation>) {
        for text in take_for_model(&current_starter()) {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
    }
}
