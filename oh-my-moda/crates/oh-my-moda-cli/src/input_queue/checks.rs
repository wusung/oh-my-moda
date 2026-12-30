//! 排隊訊息的 `UserPromptSubmit` 檢查（SA-346 第 4 批；REQ-309）。
//!
//! 訊息排入後立即在背景檢查，讀鍵盤的執行緒不等待。工作與結果都由該則排隊項目持有：
//! 取回或丟棄項目時，執行中的 hook 隨之終止。

use crate::prompt_hook::{check_in_turn, Notice, Refused};
use oh_my_moda_agent::{PromptHooks, UserMessage};
use std::sync::{Arc, Mutex, PoisonError};
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

static HOOKS: Mutex<Option<(Arc<PromptHooks>, Handle)>> = Mutex::new(None);

/// 一則訊息的檢查結果。
pub struct Finished {
    pub result: Result<UserMessage, Refused>,
    /// 檢查期間要告知使用者的事，取出訊息時才顯示。
    pub notices: Vec<Notice>,
}

struct State {
    task: AbortHandle,
    slot: Arc<Mutex<Option<Finished>>>,
}

impl Drop for State {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// 一則排隊訊息的檢查。最後一份丟棄時中止。
#[derive(Clone)]
pub struct Check(Arc<State>);

impl PartialEq for Check {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Check {}

impl std::fmt::Debug for Check {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Check").field("ready", &self.ready()).finish()
    }
}

impl Check {
    /// 開始檢查；目前的會話沒有設定 hook 時為 `None`。
    pub(super) fn start(text: &str) -> Option<Self> {
        let (hooks, handle) = HOOKS.lock().unwrap_or_else(PoisonError::into_inner).clone()?;
        let text = text.to_string();
        Some(Self::spawn(&handle, async move {
            let notices = Mutex::new(Vec::new());
            let result = check_in_turn(&hooks, &text, &|n| notices.lock().unwrap_or_else(PoisonError::into_inner).push(n)).await;
            Finished { result, notices: notices.into_inner().unwrap_or_else(PoisonError::into_inner) }
        }))
    }

    pub(super) fn spawn(handle: &Handle, work: impl std::future::Future<Output = Finished> + Send + 'static) -> Self {
        let slot = Arc::new(Mutex::new(None));
        let done = slot.clone();
        let task = handle.spawn(async move {
            let finished = work.await;
            *done.lock().unwrap_or_else(PoisonError::into_inner) = Some(finished);
        });
        Self(Arc::new(State { task: task.abort_handle(), slot }))
    }

    pub fn ready(&self) -> bool {
        self.0.task.is_finished()
    }

    /// 取出結果。沒有結果（檢查異常結束）時視為擋下，不放行沒檢查過的訊息。
    pub fn finish(&self) -> Finished {
        let finished = self.0.slot.lock().unwrap_or_else(PoisonError::into_inner).take();
        finished.unwrap_or_else(|| {
            let message = "UserPromptSubmit check did not complete; the message was not sent.".to_string();
            Finished { result: Err(Refused { message, restore: false }), notices: Vec::new() }
        })
    }
}

/// 設定之後排入的訊息所用的 hook；會話開始與切換時呼叫。須在 tokio 執行環境內。
pub fn install(hooks: Option<PromptHooks>) {
    *HOOKS.lock().unwrap_or_else(PoisonError::into_inner) = hooks.map(|hooks| (Arc::new(hooks), Handle::current()));
}
