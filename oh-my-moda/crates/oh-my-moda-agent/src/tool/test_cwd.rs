//! 單元測試共用的工作目錄鎖。行程的工作目錄是全域狀態：會切換它的測試，以及依賴它解析
//! 相對路徑的測試，都要先取得這把鎖，並行執行時才不會互相干擾（D-182）。

use std::sync::{Mutex, MutexGuard, PoisonError};

static CWD_LOCK: Mutex<()> = Mutex::new(());

/// 取得鎖；持有者 panic 不影響其他測試。
pub(crate) fn lock() -> MutexGuard<'static, ()> {
    CWD_LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}
