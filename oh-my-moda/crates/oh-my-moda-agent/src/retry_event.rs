//! stream-json 的 `system/api_retry` 事件（REQ-168 FR-168-29；D-110）。
//!
//! 只有主對話的模型請求會送：`AgenticLoop` 以 [`main_request`] 標記，subagent 與輔助呼叫沒有標記。

use oh_my_moda_model::retry::RetryNotice;
use serde_json::{Value, json};
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);

tokio::task_local! {
    /// 主對話請求的 session id；`None` 表示 subagent。
    static MAIN_SESSION: Option<String>;
}

/// 開始輸出事件；`--output-format stream-json` 印出 `system/init` 後呼叫。
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

/// 執行一次模型請求；`session` 為主對話的 session id，subagent 傳 `None`。
pub(crate) async fn main_request<F: Future>(session: Option<String>, request: F) -> F::Output {
    MAIN_SESSION.scope(session, request).await
}

/// 目前請求屬於主對話時回 session id。
fn main_session() -> Option<String> {
    MAIN_SESSION.try_with(Clone::clone).ok().flatten()
}

/// 主對話請求開始等待重試時，向 stdout 送一行事件並立即 flush。
pub(crate) fn emit(notice: &RetryNotice) {
    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let Some(session_id) = main_session() else { return };
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", event(notice, &session_id));
    let _ = out.flush();
}

fn event(notice: &RetryNotice, session_id: &str) -> Value {
    let mut event = json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": notice.attempt,
        "max_retries": notice.max_attempts,
        "retry_delay_ms": notice.delay.as_millis() as u64,
        "error_status": notice.error_status,
        "error": notice.error,
        "uuid": uuid::Uuid::new_v4().to_string(),
        "session_id": session_id,
    });
    if let Some(no_response) = notice.no_response {
        event["no_response"] = json!({
            "waited_ms": no_response.waited.as_millis() as u64,
            "retry_wait_ms": no_response.retry_wait.as_millis() as u64,
        });
    }
    event
}

#[cfg(test)]
mod tests;
