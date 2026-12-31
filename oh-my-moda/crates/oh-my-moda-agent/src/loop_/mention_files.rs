//! SA-329（REQ-301 FR-301-05、09、10）：把使用者訊息引用的檔案附在訊息之後。

use super::AgenticLoop;
use super::file_gate::cwd_and_home;
use crate::history::tokens_for_chars;
use crate::mentions::access::Access;
use crate::mentions::collect::{Limits, collect};
use crate::mentions::{MAX_MENTIONS, Places, memory};
use crate::tool::read::page::{MAX_TOKENS_ENV, parse_max_tokens};
use oh_my_moda_config::debug;
use oh_my_moda_model::traits::Generation;
use std::path::PathBuf;

impl AgenticLoop {
    /// 讀取 `texts` 引用的檔案，回傳要附上的文字。`messages` 是已有的對話；加上後超過模型的上下文上限時
    /// 回傳錯誤。在訊息寫入會話之前呼叫，失敗的訊息才不會留在會話中。
    pub(super) async fn read_mentions(&self, messages: &[Generation], texts: &[String]) -> anyhow::Result<Vec<String>> {
        if !self.expand_mentions || !texts.iter().any(|text| text.contains('@')) {
            return Ok(Vec::new());
        }
        let window = self.model.context_window().await;
        let said = messages.iter().map(|message| &message.text).chain(texts);
        let used = tokens_for_chars(said.map(|text| text.chars().count() as u64).sum());
        let mut room = window.map_or(u64::MAX, |window| u64::from(window).saturating_sub(used));
        let mut attached = Vec::new();
        let mut files = Vec::new();
        let (cwd, home) = cwd_and_home();
        let places = Places { cwd: &cwd, home: home.as_deref() };
        let access = Access::new(&self.settings.permissions, &places, self.read_fence());
        let max_tokens = parse_max_tokens(std::env::var(MAX_TOKENS_ENV).ok().as_deref());
        for text in texts {
            let found = collect(text, &places, &access, &Limits { file: max_tokens, total: room })?;
            room -= found.tokens;
            attached.extend(found.attached);
            files.extend(found.files);
            for (path, reason) in found.skipped {
                self.report_skipped(&format!("@{} was not attached: {reason}", path.display()));
            }
            if found.total > MAX_MENTIONS {
                oh_my_moda_config::terminal_output::print(|| eprintln!("warning: only the first {MAX_MENTIONS} of {} @ references were processed", found.total));
            }
        }
        // FR-301-07：附上檔案之後，載入各子目錄的記憶檔；同一會話只載入一次。
        let real_cwd = cwd.canonicalize().unwrap_or_else(|_| cwd.clone());
        let mut loaded: Vec<PathBuf> = Vec::new();
        for file in &files {
            let candidates = memory::candidates(file, &cwd);
            let read = memory::read(&candidates, &real_cwd, &access, &|path| {
                loaded.iter().any(|known| known == path) || memory::in_conversation(messages, path)
            });
            for (path, text) in read {
                let tokens = tokens_for_chars(text.chars().count() as u64);
                room = room.checked_sub(tokens).ok_or_else(|| {
                    anyhow::anyhow!("Prompt is too long: the AGENTS.md and CLAUDE.md files of the subdirectories referenced with @ do not fit in the context window")
                })?;
                loaded.push(path);
                attached.push(text);
            }
        }
        Ok(attached)
    }

    /// 互動模式顯示一行；`-p` 只寫入 debug log。路徑來自訊息，控制字元不得送到終端機。
    fn report_skipped(&self, line: &str) {
        let line = line.replace(char::is_control, "?");
        if self.render_tool_events {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{line}"));
        } else {
            debug::log("mentions", line);
        }
    }
}
