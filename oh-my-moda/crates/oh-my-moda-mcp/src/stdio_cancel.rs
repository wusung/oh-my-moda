//! stdio 的取消通知（REQ-406、SA-420 設計 §4.1）：請求逾時或 future 被丟棄時送一次
//! `notifications/cancelled`。已得到回應（等待者已被 reader 移除）或連線已關閉時不送。

use crate::connection::{write_line, SharedStdin};
use crate::reader::Pending;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::runtime::Handle;

/// 一個已送出請求的取消守衛。丟棄時若等待者仍在，移除它並在背景送出取消。
pub(crate) struct Cancel<'a> {
    pub(crate) pending: &'a std::sync::Mutex<Pending>,
    pub(crate) stdin: &'a SharedStdin,
    pub(crate) closed: &'a AtomicBool,
    pub(crate) id: u64,
}

impl Drop for Cancel<'_> {
    fn drop(&mut self) {
        let waiting = self.pending.lock().unwrap().waiters.remove(&self.id).is_some();
        if !waiting || self.closed.load(Ordering::SeqCst) {
            return;
        }
        let Ok(handle) = Handle::try_current() else { return };
        let stdin = self.stdin.clone();
        let message = json!({
            "jsonrpc": "2.0",
            "method": "notifications/cancelled",
            "params": {"requestId": self.id, "reason": "the request was abandoned by the client"},
        });
        handle.spawn(async move {
            if let Err(error) = write_line(&stdin, &message).await {
                oh_my_moda_config::debug::log("mcp", format!("cancel notification failed: {error}"));
            }
        });
    }
}
