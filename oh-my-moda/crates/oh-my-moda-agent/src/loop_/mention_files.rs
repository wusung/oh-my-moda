//! SA-329（REQ-301 FR-301-05、09、10）：把使用者訊息引用的檔案附在訊息之後。

use super::AgenticLoop;
use super::file_gate::cwd_and_home;
use crate::history::HistoryEntry;
use crate::mentions::access::Access;
use crate::mentions::collect::collect;
use crate::mentions::{MAX_MENTIONS, Places};
use crate::tool::read::page::{MAX_TOKENS_ENV, parse_max_tokens};
use oh_my_moda_config::debug;
use oh_my_moda_model::traits::Generation;

impl AgenticLoop {
    /// 附上的內容寫入會話紀錄，恢復後不重新讀檔。原訊息已由呼叫端加入，不修改。
    pub(super) fn attach_mentions(&self, messages: &mut Vec<Generation>, texts: &[String]) {
        if !self.expand_mentions || !texts.iter().any(|text| text.contains('@')) {
            return;
        }
        let (cwd, home) = cwd_and_home();
        let places = Places { cwd: &cwd, home: home.as_deref() };
        let access = Access::new(&self.settings.permissions, &places, self.read_fence());
        let max_tokens = parse_max_tokens(std::env::var(MAX_TOKENS_ENV).ok().as_deref());
        for text in texts {
            let found = collect(text, &places, &access, max_tokens);
            for text in found.attached {
                let entry = HistoryEntry::Injected { text };
                messages.push(entry.to_generation());
                self.record_history(entry);
            }
            for (path, reason) in found.skipped {
                self.report_skipped(&format!("@{} was not attached: {reason}", path.display()));
            }
            if found.total > MAX_MENTIONS {
                eprintln!("warning: only the first {MAX_MENTIONS} of {} @ references were processed", found.total);
            }
        }
    }

    /// 互動模式顯示一行；`-p` 只寫入 debug log。路徑來自訊息，控制字元不得送到終端機。
    fn report_skipped(&self, line: &str) {
        let line = line.replace(char::is_control, "?");
        if self.render_tool_events {
            eprintln!("{line}");
        } else {
            debug::log("mentions", line);
        }
    }
}
