//! REQ-310 裁決 10：`/compact` 的執行與中斷。
//! 走 `turn_interrupt::run`（Ctrl+C 與 `ommd stop` 可中止，SIGTERM 結束 ommd，行程的 SIGINT 處置於結束時還原），
//! 並使用沒有任何 hook 的 `Hooks`，因此中斷不觸發 `Interrupt`。

use crate::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_agent::compact::{CompactError, CompactOutcome};
use oh_my_moda_agent::{stream_status, Agent};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::Hooks;

/// 執行一次手動壓縮。中斷 → `CompactError::Interrupted`；對話與紀錄不變。
/// `watch_keyboard`：互動模式為 true（終端在 raw 模式，Ctrl+C 是按鍵），`-p` 為 false。
/// 互動模式與一般回合使用同一個底部區：顯示進度，輸入的訊息排隊（FR-310-26）。
pub async fn run(
    agent: &Agent,
    instructions: Option<&str>,
    session_id: String,
    watch_keyboard: bool,
) -> Result<CompactOutcome, CompactError> {
    let hooks = Hooks::new(Settings::default());
    let cfg = TurnInterruptConfig::for_session(session_id, watch_keyboard);
    let _progress = watch_keyboard.then(stream_status::compacting);
    let _bar = if watch_keyboard { crate::bottom_bar::begin_turn() } else { None };
    match turn_interrupt::run(agent.compact(instructions), &hooks, &cfg).await {
        TurnOutcome::Completed(result) => result,
        TurnOutcome::Interrupted(_) => Err(CompactError::Interrupted),
    }
}
