//! 取消單一詢問的權杖（SA-346 第 1 批）。
//!
//! 現有的 `request_cancel` 會取消**全部**等待中的詢問；平行子代理的詢問會被誤當成拒絕，
//! 所以不能用。此權杖只取消以 [`with_token`] 包住、且在本執行緒中啟動的詢問；
//! 詢問開始之前就取消也有效。

use std::cell::RefCell;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

/// 取消單一詢問；詢問開始之前就取消也有效。
#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

thread_local! {
    static CURRENT: RefCell<Option<CancelToken>> = const { RefCell::new(None) };
}

/// `run` 期間在這個執行緒開始的詢問，都由 `token` 取消。結束或 panic 時還原。
pub fn with_token<T>(token: Option<CancelToken>, run: impl FnOnce() -> T) -> T {
    let previous = CURRENT.with(|cell| cell.replace(token));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
    let _ = CURRENT.with(|cell| cell.replace(previous));
    match result {
        Ok(value) => value,
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// 這個執行緒中目前生效的取消權杖（詢問在 `start` 時讀取）。
pub(super) fn current() -> Option<CancelToken> {
    CURRENT.with(|cell| cell.borrow().clone())
}
