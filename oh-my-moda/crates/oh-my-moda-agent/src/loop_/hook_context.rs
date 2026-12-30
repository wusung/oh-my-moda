//! PreToolUse hook 的 `additionalContext`：接在工具結果之後送給模型（REQ-004 FR-004-13、14；D-202）。
//!
//! 同一次回覆的全部工具結果必須相連，中間不能夾文字，因此等整批結果送出後才依序附上；
//! 每段標明工具名稱與呼叫代號，並行呼叫時才對得到自己的結果。

use super::{AgenticLoop, stop_hook};
use crate::history::HistoryEntry;
use crate::system_reminder;
use oh_my_moda_hooks::claude_tool_name;
use oh_my_moda_model::traits::{Generation, ToolCall};

impl AgenticLoop {
    /// 保留這次呼叫的 hook 內容；不影響權限判定與執行。
    pub(super) fn hold_hook_contexts(&self, call: &ToolCall, contexts: Vec<String>) {
        let mut held = self.hook_contexts.lock().unwrap();
        for context in contexts {
            let shown = stop_hook::shorten(&context);
            let tool = claude_tool_name(&call.name);
            held.push(system_reminder::wrap(&format!(
                "PreToolUse:{tool} hook additional context (tool call {}): {shown}",
                call.id
            )));
        }
    }

    /// 一批工具結果都已加入 `messages` 後呼叫。內容寫入會話紀錄，恢復會話時不重新執行 hook。
    /// 接著附上這批工具碰到的檔案所適用的規則（REQ-182）。
    pub(super) fn flush_hook_contexts(&self, messages: &mut Vec<Generation>) {
        for text in std::mem::take(&mut *self.hook_contexts.lock().unwrap()) {
            let entry = HistoryEntry::Injected { text };
            messages.push(entry.to_generation());
            self.record_history(entry);
        }
        self.attach_rules(messages);
    }

    /// 新的一次請求不帶先前中止的工具留下的內容。
    pub(super) fn discard_pending(&self) {
        self.pending_amend.lock().unwrap().clear(); // SA-355 commit 2：不攜帶舊說明
        self.hook_contexts.lock().unwrap().clear();
        self.touched_files.lock().unwrap().clear();
    }
}
