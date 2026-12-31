//! `SessionEnd` hook 的執行資料（SA-346 批次 4；REQ-309 FR-309-08、FR-309-18、FR-309-21；AC-309-13）。
//!
//! 會話開始時取得，結束時執行。hook 不能擋下結束，也不改變結束碼；輸出全部捨棄，失敗只回傳訊息。

use super::session_start::{agent_hooks, hook_session_id};
use crate::agent::Agent;
use crate::history::HistoryRecorder;
use oh_my_moda_hooks::{Hooks, SessionEndInput};
use std::path::PathBuf;

/// 執行 hook 所需的全部資料；取得後不需要 agent 的鎖。
pub struct SessionEndHooks {
    hooks: Hooks,
    session_id: String,
    scratchpad_dir: Option<PathBuf>,
    recorder: Option<HistoryRecorder>,
}

impl Agent {
    /// 沒有設定這個事件時為 `None`。
    pub fn session_end_hooks(&self, session_id: String) -> Option<SessionEndHooks> {
        let hooks = agent_hooks(self);
        hooks.has_session_end().then(|| SessionEndHooks {
            hooks,
            session_id: hook_session_id(self, session_id),
            scratchpad_dir: self.scratchpad_dir.clone(),
            recorder: self.history_recorder.clone(),
        })
    }
}

impl SessionEndHooks {
    /// 執行全部符合的 hook，回傳失敗訊息。
    pub async fn run(&self, reason: &str) -> Vec<String> {
        let cwd = crate::exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let transcript = self.recorder.as_ref().and_then(HistoryRecorder::transcript_path);
        let input = SessionEndInput {
            session_id: &self.session_id,
            cwd: &cwd,
            scratchpad_dir: self.scratchpad_dir.as_deref(),
            transcript_path: transcript.as_deref(),
            reason,
        };
        self.hooks.run_session_end(input).await
    }
}
