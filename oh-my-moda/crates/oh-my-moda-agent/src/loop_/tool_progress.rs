//! D-111（REQ-012 FR-012-11）：stream-json 的 `tool_progress` 心跳。
//!
//! 主對話的工具每執行滿 30 秒送一則，工具結束後停止。subagent 內部的工具不送，
//! 由轉送端濾除（見 agent.rs 與 tool/agent.rs 的 forwarder）。subagent 重試等待的
//! `subagent_retry` 在 D-110 之後的第二階段實作。
use oh_my_moda_config::env;
use oh_my_moda_model::traits::ToolCall;
use serde_json::{Value, json};
use std::io::Write;
use std::time::Duration;
use tokio::time::Instant;

const INTERVAL: Duration = Duration::from_secs(30);
/// 測試用的間隔（毫秒），讓自動測試不必等 30 秒（AC-012-14）。
const INTERVAL_ENV: &str = "OMMD_TOOL_HEARTBEAT_MS";

type EventSink = Box<dyn FnMut(Value) + Send + Sync>;

fn interval() -> Duration {
    env::lookup_env(INTERVAL_ENV).and_then(|ms| ms.parse().ok()).filter(|ms| *ms > 0).map_or(INTERVAL, Duration::from_millis)
}

/// 一次工具呼叫或一次 hook 事件觸發的心跳。
pub(super) struct Heartbeat<'a> {
    /// `tool_use_id` 去掉 `-heartbeat-<n>` 的部分。
    id: String,
    name: &'a str,
    parent: &'a str,
    session_id: &'a str,
    interval: Duration,
}

/// 執行一次事件的 hook，期間送心跳（SA-138，REQ-129）；整次觸發只有一個計時器。
/// `show` 為 false（子代理、沒有要回報的 hook）或不是 stream-json 時只執行。
/// 參數沒有 hook 的命令、輸入與輸出，心跳因此不可能帶出它們（FR-129-04）。
pub(super) async fn hook<T>(event: &str, parent: &str, session_id: &str, show: bool, work: impl std::future::Future<Output = T>) -> T {
    let mut sink: Option<EventSink> = (show && crate::retry_event::enabled()).then(|| {
        // 寫不出去就略過（FR-129-06）。
        Box::new(|event: Value| drop(writeln!(std::io::stdout().lock(), "{event}"))) as EventSink
    });
    Heartbeat::for_hook(event, parent, session_id).during(&mut sink, work).await
}

impl<'a> Heartbeat<'a> {
    pub(super) fn new(call: &'a ToolCall, session_id: &'a str) -> Self {
        Self { id: call.id.clone(), name: &call.name, parent: &call.id, session_id, interval: interval() }
    }

    fn for_hook(event: &'a str, parent: &'a str, session_id: &'a str) -> Self {
        Self { id: format!("hook-{event}-{parent}"), name: event, parent, session_id, interval: interval() }
    }

    /// 等待 `work` 完成，期間定時送出心跳；沒有 `sink` 時只等待。
    pub(super) async fn during<T>(&self, sink: &mut Option<EventSink>, work: impl std::future::Future<Output = T>) -> T {
        let Some(sink) = sink else { return work.await };
        let started = Instant::now();
        let mut ticks = tokio::time::interval(self.interval);
        ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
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
            "tool_use_id": format!("{}-heartbeat-{count}", self.id),
            "tool_name": self.name,
            "parent_tool_use_id": self.parent,
            "elapsed_time_seconds": elapsed.as_secs(),
            "heartbeat": true,
            "uuid": uuid::Uuid::new_v4().to_string(),
            "session_id": self.session_id,
        })
    }
}

#[cfg(test)]
mod tests;
