//! 登記與執行目前會話的 `SessionEnd` hook（`-p` 與互動模式共用）。結束碼不變。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_agent::SessionEndHooks;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use crate::turn_interrupt::{self, TurnInterruptConfig};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::Hooks;
use std::io::Write;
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
    // 中斷時終止 hook，會話照常結束；不觸發 `Interrupt` hook。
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

/// `-p` 結束前呼叫：先送出 stdout，再執行 hook。
pub async fn finish_print(session_id: &str) {
    let _ = std::io::stdout().flush();
    let mut cfg = TurnInterruptConfig::for_session(session_id.to_string(), false);
    cfg.print = true;
    finish_to_stderr("other", &cfg).await;
}

/// 互動模式離開時呼叫；底部區已還原，不再監看鍵盤。
pub async fn finish_exit(session_id: &str) {
    let cfg = TurnInterruptConfig::for_session(session_id.to_string(), false);
    finish_to_stderr("prompt_input_exit", &cfg).await;
}

/// 是否有登記但尚未執行的 hook；沒有時互動模式不需要顯示進度。
pub fn pending() -> bool {
    CURRENT.lock().unwrap().is_some()
}
