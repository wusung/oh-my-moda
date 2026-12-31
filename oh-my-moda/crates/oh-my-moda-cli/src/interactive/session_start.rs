//! 互動模式的 `SessionStart` hook：在背景執行，不阻擋畫面；第一則訊息等它完成才送出（SA-346）。

use super::submission;
use oh_my_moda_agent::{Agent, SessionStartHooks};
use oh_my_moda_cli::session_start::notices;
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_cli::{bottom_bar, render, turn_status};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::{Hooks, InterruptSource, SessionStartOutcome};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::task::JoinHandle;
use uuid::Uuid;

/// 執行中或已完成、內容還沒寫入對話的 hook；丟棄時中止執行。
struct Running {
    hooks: Arc<SessionStartHooks>,
    handle: JoinHandle<SessionStartOutcome>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

/// 目前會話的 hook，最多一個。
static CURRENT: Mutex<Option<Running>> = Mutex::new(None);

fn replace(next: Option<Running>) -> Option<Running> {
    std::mem::replace(&mut *CURRENT.lock().unwrap_or_else(PoisonError::into_inner), next)
}

/// 會話開始：在背景執行 hook，並中止前一個會話還沒完成的。不等待，可在持有 agent 鎖時呼叫。
pub(super) fn begin(agent: &Agent, session: Option<Uuid>, source: &'static str) {
    let hooks = agent.session_start_hooks(turn_interrupt::session_key(session), source, agent.model.model_name());
    drop(replace(hooks.map(|hooks| {
        let hooks = Arc::new(hooks);
        let running = Arc::clone(&hooks);
        Running { hooks, handle: tokio::spawn(async move { running.run().await }) }
    })));
}

/// 等 hook 完成，顯示通知並把內容寫入對話；須在回合開始之前呼叫。
/// 被中斷時中止 hook，不寫入內容。
pub(super) async fn finish(session: Option<Uuid>) -> Result<(), InterruptSource> {
    let Some(mut running) = replace(None) else { return Ok(()) };
    let outcome = if running.handle.is_finished() {
        TurnOutcome::Completed((&mut running.handle).await)
    } else {
        turn_status::begin();
        let cfg = TurnInterruptConfig::for_session(turn_interrupt::session_key(session), render::interactive());
        let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
        // 回合還沒開始，中斷不觸發 `Interrupt` hook。
        turn_interrupt::run(&mut running.handle, &Hooks::new(Settings::default()), &cfg).await
    };
    match outcome {
        TurnOutcome::Completed(Ok(outcome)) => {
            notices(&outcome).into_iter().for_each(submission::show);
            running.hooks.record(&outcome.contexts);
            Ok(())
        }
        TurnOutcome::Completed(Err(_)) => Ok(()), // hook 的執行緒異常結束，等同沒有內容
        TurnOutcome::Interrupted(source) => Err(source),
    }
}
