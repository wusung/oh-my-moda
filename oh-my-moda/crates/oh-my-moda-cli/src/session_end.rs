//! `SessionEnd` hook 的結果轉成 CLI 的通知（`-p` 與互動模式共用）。
//!
//! 最多登記一份；取出後就不會再執行第二次。失敗訊息經 `strip_terminal_controls`
//! 後印到 stderr；結束碼不變。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::SessionEndHooks;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use crate::turn_interrupt::{self, TurnInterruptConfig};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::Hooks;
use std::sync::Mutex;

/// 目前會話結束時要執行的 hook，最多一份；取出後就不會再執行第二次。
static CURRENT: Mutex<Option<SessionEndHooks>> = Mutex::new(None);

/// 會話開始時登記；取代前一份。
pub fn begin(agent: &Agent, session_id: String) {
    *CURRENT.lock().unwrap() = agent.session_end_hooks(session_id);
}

/// 取出並執行，回傳已去除控制碼的失敗訊息。沒有登記時立刻回空清單。
pub async fn finish(reason: &str, cfg: &TurnInterruptConfig) -> Vec<String> {
    let Some(hooks) = CURRENT.lock().unwrap().take() else { return Vec::new() };
    match turn_interrupt::run(hooks.run(reason), &Hooks::new(Settings::default()), cfg).await {
        turn_interrupt::TurnOutcome::Completed(messages) => messages
            .into_iter()
            .map(|m| strip_terminal_controls(&m))
            .collect(),
        turn_interrupt::TurnOutcome::Interrupted(_) => Vec::new(),
    }
}

/// 同 `finish`，並把訊息印到 stderr。
pub async fn finish_to_stderr(reason: &str, cfg: &TurnInterruptConfig) {
    for message in finish(reason, cfg).await {
        eprintln!("{message}");
    }
}

/// 是否有登記但尚未執行的 hook（互動模式用來決定要不要閃動畫面）。
pub fn pending() -> bool {
    CURRENT.lock().unwrap().is_some()
}
