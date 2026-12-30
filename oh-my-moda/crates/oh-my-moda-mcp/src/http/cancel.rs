//! 取消通知（REQ-319 FR-319-09、裁決 3）：逾時、閒置或請求的 future 被丟棄時送 `notifications/cancelled`。
//! 請求正常結束或已得到回應時解除（[`Cancel::disarm`]）。送出在背景進行，呼叫端不等待；沒有 runtime 時不送。

use super::response::REPLY_TIMEOUT;
use super::HttpConnection;
use oh_my_moda_model::tls::describe_error;
use serde_json::json;
use tokio::runtime::Handle;

/// 一次 `request` 的取消守衛。預設為啟用；丟棄時仍啟用就送出取消。
pub(super) struct Cancel<'a> {
    conn: &'a HttpConnection,
    id: u64,
    reason: &'static str,
    armed: bool,
}

impl<'a> Cancel<'a> {
    pub(super) fn new(conn: &'a HttpConnection, id: u64) -> Self {
        // 新版連線：關閉串流即取消，不送 notifications/cancelled。
        let modern = conn.session.lock().unwrap().modern;
        Self { conn, id, reason: "the request was abandoned by the client", armed: !modern }
    }

    /// 請求已有結果（成功、錯誤回應或關閉），不再送取消。
    pub(super) fn disarm(&mut self) {
        self.armed = false;
    }

    pub(super) fn set_reason(&mut self, reason: &'static str) {
        self.reason = reason;
    }
}

impl Drop for Cancel<'_> {
    fn drop(&mut self) {
        // 關閉後不送取消（shutdown 造成的中止，NFR-319-04），即使請求未被再次輪詢。
        if !self.armed || self.conn.is_closed() {
            return;
        }
        let Ok(handle) = Handle::try_current() else { return };
        let body = json!({
            "jsonrpc": "2.0",
            "method": "notifications/cancelled",
            "params": {"requestId": self.id, "reason": self.reason},
        });
        // 以目前的 session 送出（404 後重新初始化時即新的 session）。
        let request = self.conn.post(&body, &self.conn.snapshot());
        let server = self.conn.server.clone();
        handle.spawn(async move {
            let problem = match tokio::time::timeout(REPLY_TIMEOUT, request.send()).await {
                Err(_) => "timed out".to_string(),
                Ok(Err(e)) => describe_error(&e.without_url()),
                Ok(Ok(resp)) if resp.status().is_success() => return,
                Ok(Ok(resp)) => format!("HTTP {}", resp.status().as_u16()),
            };
            oh_my_moda_config::debug::log("mcp", format!("MCP server {server:?}: cancel notification failed: {problem}"));
        });
    }
}
