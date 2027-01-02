//! stream-json 的 `system/api_retry` 與子代理 `tool_progress` 重試事件（REQ-168 FR-168-29；REQ-012 FR-012-11；D-110、D-111）。
//!
//! 只有主對話的模型請求會送 `system/api_retry`：`AgenticLoop` 以 [`main_request`] 標記，subagent 與輔助呼叫沒有標記。
//! 子代理的重試會送 `tool_progress`（含 `subagent_retry`）：`tool/agent.rs` 以 [`subagent_request`] 標記。

use oh_my_moda_model::retry::RetryNotice;
use serde_json::{Value, json};
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

static ENABLED: AtomicBool = AtomicBool::new(false);

tokio::task_local! {
    /// 主對話請求的 session id；`None` 表示 subagent。
    static MAIN_SESSION: Option<String>;
    /// 子代理重試上下文；`None` 表示非子代理執行。
    static SUBAGENT_RETRY: Option<SubagentRetryCtx>;
}

/// 子代理重試事件所需的上下文。
#[derive(Clone)]
pub(crate) struct SubagentRetryCtx {
    /// 產生該子代理的 `Agent` 工具呼叫 id。
    pub parent_tool_use_id: String,
    /// 子代理類型名稱。
    pub subagent_type: String,
    /// 子代理代號（subagent_id）。
    pub agent_id: String,
    /// `agent_<助手訊息 id>`；同一助手訊息平行啟動的子代理共用。
    pub tool_use_id: String,
    /// 所屬 session id。
    pub session_id: String,
    /// 子代理 `Agent` 呼叫開始時間，用於 `elapsed_time_seconds`。
    pub started_at: Instant,
    /// 是否已發出過子代理重試事件（用於判斷是否需發出恢復事件）。
    pub retried: Arc<AtomicBool>,
}

/// 開始輸出事件；`--output-format stream-json` 印出 `system/init` 後呼叫。
pub fn enable() {
    ENABLED.store(true, Ordering::SeqCst);
}

/// 是否在輸出 stream-json 事件。
pub(crate) fn enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

/// 執行一次模型請求；`session` 為主對話的 session id，subagent 傳 `None`。
pub(crate) async fn main_request<F: Future>(session: Option<String>, request: F) -> F::Output {
    MAIN_SESSION.scope(session, request).await
}

/// 目前請求屬於主對話時回 session id。
pub(crate) fn main_session() -> Option<String> {
    MAIN_SESSION.try_with(Clone::clone).ok().flatten()
}

/// 執行一次子代理請求；`ctx` 為子代理重試上下文。
pub(crate) async fn subagent_request<F: Future>(ctx: SubagentRetryCtx, request: F) -> F::Output {
    SUBAGENT_RETRY.scope(Some(ctx), request).await
}

/// 目前請求屬於子代理時回上下文。
pub(crate) fn subagent_ctx() -> Option<SubagentRetryCtx> {
    SUBAGENT_RETRY.try_with(Clone::clone).ok().flatten()
}

/// 主對話請求開始等待重試時，向 stdout 送一行 `system/api_retry` 事件並立即 flush。
pub(crate) fn emit(notice: &RetryNotice) {
    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }
    // Subagent 重試不送 system/api_retry（D-111：子代理重試改送 tool_progress，見 subagent_retry_event）。
    if subagent_ctx().is_some() {
        return;
    }
    let Some(session_id) = main_session() else { return };
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", api_retry_event(notice, &session_id));
    let _ = out.flush();
}

/// 子代理開始等待重試時，向 stdout 送一行 `tool_progress`（含 `subagent_retry`）事件並立即 flush。
pub(crate) fn emit_subagent_retry(notice: &RetryNotice, ctx: &SubagentRetryCtx) {
    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }
    ctx.retried.store(true, Ordering::SeqCst);
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", subagent_retry_event(notice, ctx));
    let _ = out.flush();
}

/// 子代理恢復後（重試結束成功），向 stdout 送一行不含 `subagent_retry` 與 `heartbeat` 的 `tool_progress` 事件。
pub(crate) fn emit_subagent_recovered(ctx: &SubagentRetryCtx) {
    if !ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", subagent_recovered_event(ctx));
    let _ = out.flush();
}

fn api_retry_event(notice: &RetryNotice, session_id: &str) -> Value {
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

fn subagent_retry_event(notice: &RetryNotice, ctx: &SubagentRetryCtx) -> Value {
    json!({
        "type": "tool_progress",
        "tool_use_id": ctx.tool_use_id,
        "tool_name": "Agent",
        "parent_tool_use_id": ctx.parent_tool_use_id,
        "elapsed_time_seconds": ctx.started_at.elapsed().as_secs(),
        "uuid": uuid::Uuid::new_v4().to_string(),
        "session_id": ctx.session_id,
        "subagent_type": ctx.subagent_type,
        "subagent_retry": {
            "agent_id": ctx.agent_id,
            "attempt": notice.attempt,
            "max_retries": notice.max_attempts,
            "retry_delay_ms": notice.delay.as_millis() as u64,
            "error_status": notice.error_status,
            "error_category": notice.error,
        },
    })
}

fn subagent_recovered_event(ctx: &SubagentRetryCtx) -> Value {
    json!({
        "type": "tool_progress",
        "tool_use_id": ctx.tool_use_id,
        "tool_name": "Agent",
        "parent_tool_use_id": ctx.parent_tool_use_id,
        "elapsed_time_seconds": ctx.started_at.elapsed().as_secs(),
        "uuid": uuid::Uuid::new_v4().to_string(),
        "session_id": ctx.session_id,
    })
}

#[cfg(test)]
mod tests;
