//! `-p`：啟動時執行 `SessionStart` hook、印通知、把內容寫入對話（SA-346 Commit 2）。
//!
//! stream-json 每個回合都會進到 `run_turns`，故以 static 判斷保證每個行程只執行一次。

use oh_my_moda_agent::agent::Agent;
use oh_my_moda_cli::prompt_hook;
use oh_my_moda_cli::session_start::notices;
use oh_my_moda_cli::turn_interrupt::TurnInterrupted;
use std::sync::atomic::{AtomicBool, Ordering};

/// 每個行程只執行一次 `SessionStart` hook（stream-json 多輪皆進 `run_turns`）。
static RUN_SESSION_START: AtomicBool = AtomicBool::new(false);

/// 執行 `SessionStart` hook、以 `print_notice` 通知、以 `emit_event` 發事件、把內容寫入對話。
/// 中斷時回傳 `TurnInterrupted`；沒有符合的 hook 或已執行過時直接回傳 `Ok(())`。
pub(super) async fn run_session_start(
    agent: &mut Agent,
    source: &'static str,
    session_id: &str,
) -> Result<(), TurnInterrupted> {
    if RUN_SESSION_START.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let Some(hooks) = agent.session_start_hooks(session_id.to_string(), source, None) else { return Ok(()) };
    let outcome = hooks.run().await;
    for notice in notices(&outcome) {
        if let Some(event) = prompt_hook::print_notice(notice, session_id) {
            agent.emit_event(event);
        }
    }
    hooks.record(&outcome.contexts);
    Ok(())
}
