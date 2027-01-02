//! 回合進行中不排隊、立即執行的命令（REQ-097 FR-097-03）。

use std::sync::{Arc, Mutex};

type Handler = Arc<dyn Fn() + Send + Sync>;

static STATUS: Mutex<Option<Handler>> = Mutex::new(None);

/// 回合期間持有；丟棄後恢復為排隊。
pub struct Installed(());
impl Drop for Installed {
    fn drop(&mut self) {
        *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// 這個回合進行中輸入的 `/status` 由 `handler` 處理。
/// `handler` 在讀鍵盤的執行緒上呼叫，而且佇列的鎖被持有：不可等待，也不可存取佇列。
pub fn during_turn(handler: impl Fn() + Send + Sync + 'static) -> Installed {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(handler));
    Installed(())
}

/// `text` 是立即執行的命令而且有登記時執行並回 `true`。
///
/// 只比對第一個以空白分開的字是否等於 `/status`；`/statusline` 不算。
/// 先複製 `Handler`、放開 `STATUS` 的鎖，再呼叫。
pub(super) fn run(text: &str) -> bool {
    let head = text.split_whitespace().next();
    let handler = {
        let status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
        if head != Some("/status") {
            return false;
        }
        status.as_ref().map(Arc::clone)
    };
    let Some(handler) = handler else { return false };
    handler();
    true
}
