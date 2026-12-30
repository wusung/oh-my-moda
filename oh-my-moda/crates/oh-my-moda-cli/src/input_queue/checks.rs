//! 排隊訊息的 `UserPromptSubmit` 檢查（SA-346 第 4 批；REQ-309）。
//! 每則排隊訊息建立一檢查工作；鍵盤執行緒不等待檢查完成，結果放在自己的 Mutex，
//! 不佔 `QUEUE` 鎖。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use oh_my_moda_agent::{PromptHooks, UserMessage};
use crate::prompt_hook::{check_in_turn, Notice, Refused};

/// 檢查工作的對外狀態。
pub enum CheckStatus {
    /// 已完成：通過（可送，攜帶 contexts）或被擋下（攜帶理由），並附上檢查期間收到的 Notice。
    Done(Result<UserMessage, Refused>, Vec<Notice>),
}

struct Entry {
    task: Option<tokio::task::JoinHandle<()>>,
    done: Option<(Result<UserMessage, Refused>, Vec<Notice>)>,
}

struct Inner {
    next: AtomicU64,
    by_id: Mutex<HashMap<u64, Entry>>,
}

struct Checks {
    inner: Arc<Inner>,
    hooks: Mutex<Option<Arc<PromptHooks>>>,
    handle: Mutex<Option<tokio::runtime::Handle>>,
}

impl Checks {
    fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                next: AtomicU64::new(0),
                by_id: Mutex::new(HashMap::new()),
            }),
            hooks: Mutex::new(None),
            handle: Mutex::new(None),
        }
    }
}

static CHECKS: OnceLock<Checks> = OnceLock::new();

fn checks() -> &'static Checks {
    CHECKS.get_or_init(Checks::new)
}

/// 安裝要用於排隊訊息檢查的 hook。沒有安裝時不建立任何檢查，該則視為已完成。
pub fn install(hooks: Option<PromptHooks>) {
    let c = checks();
    *c.hooks.lock().unwrap() = hooks.map(Arc::new);
    *c.handle.lock().unwrap() = Some(tokio::runtime::Handle::current());
}

/// 為一則訊息啟動檢查，回傳檢查編號；沒有安裝 hook 時回傳 `None`（視為已完成）。
pub fn check(text: String) -> Option<u64> {
    let c = checks();
    let hooks = c.hooks.lock().unwrap().clone();
    let handle = c.handle.lock().unwrap().clone();
    let (hooks, handle) = match (hooks, handle) {
        (Some(h), Some(handle)) => (h, handle),
        _ => return None,
    };
    let id = c.inner.next.fetch_add(1, Ordering::Relaxed);
    c.inner.by_id.lock().unwrap().insert(id, Entry { task: None, done: None });
    let inner = c.inner.clone();
    let handle_task = handle.spawn(async move {
        let notices = Mutex::new(Vec::new());
        let result = check_in_turn(&hooks, &text, &|n| notices.lock().unwrap().push(n)).await;
        let done = (result, notices.into_inner().unwrap());
        let mut by_id = inner.by_id.lock().unwrap();
        if let Some(entry) = by_id.get_mut(&id) {
            entry.done = Some(done);
        }
    });
    {
        let mut by_id = c.inner.by_id.lock().unwrap();
        if let Some(entry) = by_id.get_mut(&id) {
            entry.task = Some(handle_task);
        }
    }
    Some(id)
}

/// 該檢查編號是否已完成；`None` 表示編號不存在。
pub fn is_done(id: u64) -> Option<bool> {
    let c = checks();
    let by_id = c.inner.by_id.lock().unwrap();
    match by_id.get(&id) {
        Some(entry) => Some(entry.done.is_some()),
        None => None,
    }
}

/// 取出並移除檢查編號的結果；尚未完成或不存在時回傳 `None`。
pub fn take(id: u64) -> Option<CheckStatus> {
    let c = checks();
    let mut by_id = c.inner.by_id.lock().unwrap();
    let entry = by_id.remove(&id)?;
    match entry.done {
        Some(done) => Some(CheckStatus::Done(done.0, done.1)),
        None => None,
    }
}

/// 中止檢查並移除登記。訊息被召回或捨棄時呼叫。
pub fn abort(id: u64) {
    let c = checks();
    let mut by_id = c.inner.by_id.lock().unwrap();
    if let Some(entry) = by_id.get_mut(&id) {
        if entry.done.is_none() {
            if let Some(task) = entry.task.take() {
                task.abort();
            }
        }
        by_id.remove(&id);
    }
}
