//! 有 `paths` 的規則：Read、Write、Edit 碰到符合的檔案時附上（REQ-182 FR-182-04、11）。
//!
//! 是否已附上，看規則的標記是否還在這次請求的對話中：壓縮後消失就會再附一次，恢復會話時不重複。

use super::AgenticLoop;
use crate::claude_md::rules;
use crate::history::HistoryEntry;
use crate::tool::file_access::FileTarget;
use oh_my_moda_config::tool_names::canonical;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 記下工具碰到的檔案。讀取不論成敗都算；寫入與修改要成功（Claude Code 2.1.358 實測）。
    pub(super) fn touch_file(&self, tool: &str, target: Option<&FileTarget>, failed: bool) {
        let counts = match canonical(tool).as_str() {
            "read" => true,
            "write" | "edit" => !failed,
            _ => false,
        };
        if let Some(target) = target.filter(|_| counts) {
            self.touched_files.lock().unwrap().push(target.path().to_path_buf());
        }
    }

    /// 一批工具結果都已加入 `messages` 後呼叫；內容寫入會話紀錄。
    pub(super) fn attach_rules(&self, messages: &mut Vec<Generation>) {
        let touched = std::mem::take(&mut *self.touched_files.lock().unwrap());
        let Some(source) = self.system_prompt_source.as_ref().filter(|_| !touched.is_empty()) else { return };
        let scoped = source.claude_md.scoped();
        if scoped.is_empty() {
            return;
        }
        for file in touched {
            let real = file.canonicalize().ok();
            for rule in scoped.iter().filter(|rule| rule.applies(&file, real.as_deref())) {
                if messages.iter().any(|m| m.tool_calls.is_empty() && m.text.starts_with(&rule.head)) {
                    continue;
                }
                rules::log(&format!("on-demand:{}", file.display()), &rule.path);
                let entry = HistoryEntry::Injected { text: rule.text.clone() };
                messages.push(entry.to_generation());
                self.record_history(entry);
            }
        }
    }
}
