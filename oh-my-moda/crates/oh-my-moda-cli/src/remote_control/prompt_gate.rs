//! 遠端訊息送出前執行 `UserPromptSubmit` hook（SA-346 第 3 批；REQ-309）。
//! 不使用互動模式的檢查：它會接管伺服器的訊號與鍵盤，並把訊息放回本機的輸入列。

use log::{info, warn};
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::prompt_hook::{check_in_turn, Notice};
use std::future::Future;
use std::sync::{Mutex, PoisonError};

pub(super) enum Gate {
    /// 可以送出；hook 的內容已交給 agent，由接著的回合附上。
    Passed,
    /// 沒有送出；內容是給用戶端的完整說明。
    Refused(String),
    Disconnected,
}

/// 檢查一則訊息。`closed` 完成表示用戶端已斷線，執行中的 hook 隨之終止。
pub(super) async fn check(input: &str, agent: &Mutex<Agent>, session_id: &str, closed: impl Future<Output = ()>) -> Gate {
    let hooks = agent.lock().unwrap_or_else(PoisonError::into_inner).prompt_hooks(session_id.to_string(), None);
    let Some(hooks) = hooks else { return Gate::Passed };
    let checked = tokio::select! {
        biased;
        () = closed => return Gate::Disconnected,
        checked = check_in_turn(&hooks, input, &show) => checked,
    };
    match checked {
        Ok(message) => {
            agent.lock().unwrap_or_else(PoisonError::into_inner).hold_prompt_contexts(message.contexts);
            Gate::Passed
        }
        Err(refused) => Gate::Refused(refused.message),
    }
}

/// 伺服器的終端機只顯示控制台，其餘寫進 log。
fn show(notice: Notice) {
    match notice {
        Notice::Warning(text) | Notice::Failure(text) => warn!("{text}"),
        Notice::System(text) => info!("{text}"),
    }
}
