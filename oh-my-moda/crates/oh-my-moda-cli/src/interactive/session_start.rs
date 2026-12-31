//! 互動模式的 `SessionStart` hook：背景執行，不阻擋畫面；第一則訊息等它完成才送出（SA-346 Commit 3）。
//!
//! `begin` 將 hook 擲到背景執行並把 `JoinHandle` 留在模組靜態槽中；`finish` 等待它完成（可中斷）、
//! 顯示通知、把內容寫入對話。被中斷時不寫入內容，回傳 `Err(InterruptSource)`。

use super::submission;
use oh_my_moda_agent::Agent;
use oh_my_moda_cli::session_start::notices;
use oh_my_moda_cli::turn_interrupt::{self, TurnInterruptConfig, TurnOutcome};
use oh_my_moda_cli::{bottom_bar, render, turn_status};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_hooks::{Hooks, InterruptSource, SessionStartOutcome};
use oh_my_moda_model::traits::Model;
use std::sync::{Mutex, PoisonError};
use uuid::Uuid;

/// 本行程內尚未完成的 `SessionStart` 執行（至多一個；`begin` 會先 abort 前一個）。
static SESSION_START: Mutex<
    Option<(
        std::sync::Arc<oh_my_moda_agent::SessionStartHooks>,
        tokio::task::JoinHandle<SessionStartOutcome>,
    )>,
> = Mutex::new(None);

/// 啟動 `SessionStart` hook 至背景執行。`model` 取目前的模型名稱。
/// 沒有符合的 hook 時將槽位清成 `None`。本函式不 `await`，可在持有 agent 鎖時呼叫。
pub(crate) fn begin(agent: &Agent, session: &str, source: &'static str) {
    let mut slot = SESSION_START.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, handle)) = slot.take() {
        handle.abort();
    }
    let Some(hooks) = agent.session_start_hooks(session.to_string(), source, agent.model.model_name()) else {
        *slot = None;
        return;
    };
    let hooks = std::sync::Arc::new(hooks);
    let handle = tokio::spawn({
        let hooks = hooks.clone();
        async move { hooks.run() }
    });
    *slot = Some((hooks, handle));
}

/// 等待背景中的 `SessionStart` hook 完成（可中斷），顯示通知並把內容寫入對話。
/// 被中斷時不寫入內容，回傳 `Err(InterruptSource)`。
pub(crate) async fn finish(session: Option<Uuid>) -> Result<(), InterruptSource> {
    let Some((hooks, handle)) = SESSION_START
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    else {
        return Ok(());
    };
    let key = turn_interrupt::session_key(session);
    let mut cfg = TurnInterruptConfig::for_session(key, render::interactive());
    let outcome = {
        let _bar = if cfg.watch_keyboard { bottom_bar::begin_turn() } else { None };
        turn_interrupt::run(
            async { handle.await },
            &Hooks::new(Settings::default()),
            &cfg,
        )
        .await
    };
    match outcome {
        TurnOutcome::Completed(Ok(outcome)) => {
            for notice in notices(&outcome) {
                submission::show(notice);
            }
            hooks.record(&outcome.contexts);
            Ok(())
        }
        TurnOutcome::Completed(Err(_)) => Ok(()),
        TurnOutcome::Interrupted(source) => Err(source),
    }
}
