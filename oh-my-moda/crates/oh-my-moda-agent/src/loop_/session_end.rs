//! `SessionEnd` hook 的執行資料（SA-346 批次 4；REQ-309 FR-309-08、FR-309-18、FR-309-21；AC-309-13）。
//!
//! 會話結束時執行，每個會話恰好一次。hook 不能擋下結束，也不改變結束碼；輸出全捨棄，
//! 失敗只回傳訊息。

use super::session_start::agent_hooks;
use crate::agent::Agent;
use crate::exec_cwd;
use oh_my_moda_hooks::{Hooks, SessionEndInput};

/// 執行 hook 所需的全部資料；取得後不需要 agent 的鎖。
pub struct SessionEndHooks {
    hooks: Hooks,
    session_id: String,
}

impl Agent {
    /// 沒有符合的 hook 時為 `None`。
    pub fn session_end_hooks(&self, session_id: String) -> Option<SessionEndHooks> {
        let hooks = agent_hooks(self);
        hooks.has_session_end().then(|| SessionEndHooks {
            hooks,
            session_id,
        })
    }
}

impl SessionEndHooks {
    /// 執行全部符合的 hook，回傳失敗訊息。
    pub async fn run(&self, reason: &str) -> Vec<String> {
        let cwd = exec_cwd::current().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let input = SessionEndInput {
            session_id: &self.session_id,
            cwd: &cwd,
            scratchpad_dir: None,
            transcript_path: None,
            reason,
        };
        self.hooks.run_session_end(input).await
    }
}

#[cfg(test)]
mod tests;
