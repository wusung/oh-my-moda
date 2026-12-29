//! 權限提示的進行狀態（D-188）：此時中斷 turn 等於拒絕這次操作，`Interrupt` hook 的 `reason` 不同。

use std::sync::atomic::{AtomicUsize, Ordering};

static ASKING: AtomicUsize = AtomicUsize::new(0);

/// 權限提示進行中的標記；丟棄時解除，turn 被中斷而丟棄 future 時也是。
pub struct Asking(());

impl Asking {
    pub fn begin() -> Self {
        ASKING.fetch_add(1, Ordering::SeqCst);
        Self(())
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        ASKING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// 是否有權限提示正在等使用者決定。
pub fn asking() -> bool {
    ASKING.load(Ordering::SeqCst) > 0
}
