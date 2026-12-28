//! D-111（REQ-012 FR-012-11）：stream-json 的 `tool_progress` 心跳。
//!
//! 主對話的工具每執行滿 30 秒送一則，工具結束後停止。subagent 內部的工具不送，
//! 由轉送端濾除（見 agent.rs 與 tool/agent.rs 的 forwarder）。subagent 重試等待的
//! `subagent_retry` 在 D-110 之後的第二階段實作。
use oh_my_moda_config::env;
use oh_my_moda_model::traits::ToolCall;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(30);
/// 測試用的間隔（毫秒），讓自動測試不必等 30 秒（AC-012-14）。
const INTERVAL_ENV: &str = "OMMD_TOOL_HEARTBEAT_MS";

type EventSink = Box<dyn FnMut(Value) + Send + Sync>;

/// 一次工具呼叫的心跳。
pub(super) struct Heartbeat<'a> {
    call: &'a ToolCall,
    session_id: &'a str,
    interval: Duration,
}

impl<'a> Heartbeat<'a> {
    pub(super) fn new(call: &'a ToolCall, session_id: &'a str) -> Self {
        let interval = env::lookup_env(INTERVAL_ENV)
            .and_then(|ms| ms.parse().ok())
            .filter(|ms| *ms > 0)
            .map_or(INTERVAL, Duration::from_millis);
        Self { call, session_id, interval }
    }

    /// 等待 `work` 完成，期間定時送出心跳；沒有 `sink` 時只等待。
    pub(super) async fn during<T>(&self, sink: &mut Option<EventSink>, work: impl std::future::Future<Output = T>) -> T {
        let Some(sink) = sink else { return work.await };
        let started = Instant::now();
        let mut ticks = tokio::time::interval(self.interval);
        ticks.tick().await; // 第一次立即完成，不先送心跳
        tokio::pin!(work);
        let mut count = 0u64;
        loop {
            tokio::select! {
                biased;
                output = &mut work => return output,
                _ = ticks.tick() => sink(self.event(count, started.elapsed())),
            }
            count += 1;
        }
    }

    /// 只含識別與時間，不含工具參數。
    fn event(&self, count: u64, elapsed: Duration) -> Value {
        json!({
            "type": "tool_progress",
            "tool_use_id": format!("{}-heartbeat-{count}", self.call.id),
            "tool_name": self.call.name,
            "parent_tool_use_id": self.call.id,
            "elapsed_time_seconds": elapsed.as_secs(),
            "heartbeat": true,
            "uuid": uuid::Uuid::new_v4().to_string(),
            "session_id": self.session_id,
        })
    }
}

#[cfg(test)]
mod tests;
