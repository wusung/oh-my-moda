//! 主對話串流的即時狀態（SA-210／REQ-207 FR-207-05）：是否已收到回應、輸出 token、thinking 起訖。
//!
//! 由互動模式的主迴圈寫入（[`generate`]）、底部區讀取（[`snapshot`]）；subagent、分類器與
//! 評估器的呼叫不經過這裡。只觀察串流事件，不改變送給模型或回傳的內容。
//!
//! token 數：訊息進行中以已收到的字元數估算（4 字元 1 token，與 `history::estimate_tokens`
//! 相同），端點回報 `usage` 後改用實際值；同一回合內對外的數字不會變小。

use oh_my_moda_model::Model;
use oh_my_moda_model::traits::Generation;
use serde_json::Value;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

static STATUS: Mutex<Status> = Mutex::new(Status::new());
/// 正在壓縮對話（REQ-310 FR-310-26）的開始時間。
static COMPACTING: Mutex<Option<Instant>> = Mutex::new(None);

/// 某一時刻的狀態。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// 本回合已收到模型的回應資料。
    pub received: bool,
    pub output_tokens: u64,
    pub thinking: Option<Thinking>,
}

/// 最近一段 thinking。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thinking {
    /// 進行中，已持續的時間。
    Active(Duration),
    /// 已結束：持續了多久、多久以前結束。
    Ended { lasted: Duration, ago: Duration },
}

#[derive(Debug, Clone, Copy)]
struct Span {
    start: Instant,
    end: Option<Instant>,
}

#[derive(Debug)]
struct Status {
    received: bool,
    /// 已結束訊息的 token 數。
    finished: u64,
    /// 進行中訊息已收到的字元數。
    chars: u64,
    /// 進行中訊息由端點回報的 token 數（`message_delta`）。
    reported: u64,
    /// 本回合顯示過的最大值。
    peak: u64,
    thinking: Option<Span>,
}

impl Status {
    const fn new() -> Self {
        Self { received: false, finished: 0, chars: 0, reported: 0, peak: 0, thinking: None }
    }

    /// 處理一個 Anthropic SSE 事件。
    fn observe(&mut self, event: &Value, now: Instant) {
        self.received = true;
        match event["type"].as_str() {
            Some("message_start") => {
                // 重試會重新開始一則訊息；上一次沒收完的不算。
                (self.chars, self.reported) = (0, 0);
                self.thinking = None;
            }
            Some("content_block_start") => match event["content_block"]["type"].as_str() {
                Some("thinking" | "redacted_thinking") => self.begin_thinking(now),
                _ => self.end_thinking(now),
            },
            Some("content_block_delta") => self.observe_delta(&event["delta"], now),
            Some("content_block_stop") => self.end_thinking(now),
            Some("message_delta") => {
                self.end_thinking(now);
                self.reported = event["usage"]["output_tokens"].as_u64().unwrap_or(self.reported);
            }
            _ => {}
        }
        self.peak = self.peak.max(self.finished + self.current());
    }

    fn observe_delta(&mut self, delta: &Value, now: Instant) {
        let key = match delta["type"].as_str() {
            Some("thinking_delta") => {
                if self.thinking.is_none_or(|t| t.end.is_some()) {
                    self.begin_thinking(now); // 端點沒送 thinking 的 content_block_start
                }
                "thinking"
            }
            Some("text_delta") => "text",
            Some("input_json_delta") => "partial_json",
            _ => return, // 簽章等不計
        };
        if key != "thinking" {
            self.end_thinking(now);
        }
        self.chars += delta[key].as_str().map_or(0, |s| s.chars().count() as u64);
    }

    fn begin_thinking(&mut self, now: Instant) {
        self.thinking = Some(Span { start: now, end: None });
    }

    fn end_thinking(&mut self, now: Instant) {
        if let Some(span) = self.thinking.as_mut() {
            span.end.get_or_insert(now);
        }
    }

    /// 進行中訊息的 token 數：有回報用回報值，否則估算。
    fn current(&self) -> u64 {
        if self.reported > 0 { self.reported } else { self.chars.div_ceil(4) }
    }

    /// 一次模型呼叫結束；`usage` 是回應中的實際輸出 token（失敗或未回報為 `None`）。
    fn finish(&mut self, ok: bool, usage: Option<u64>, now: Instant) {
        self.received |= ok; // 端點不支援串流時沒有事件
        self.end_thinking(now);
        if ok {
            self.finished += usage.filter(|n| *n > 0).unwrap_or_else(|| self.current());
        }
        (self.chars, self.reported) = (0, 0);
        self.peak = self.peak.max(self.finished);
    }

    fn snapshot(&self, now: Instant) -> Snapshot {
        let thinking = self.thinking.map(|t| match t.end {
            None => Thinking::Active(now.saturating_duration_since(t.start)),
            Some(end) => Thinking::Ended {
                lasted: end.saturating_duration_since(t.start),
                ago: now.saturating_duration_since(end),
            },
        });
        Snapshot { received: self.received, output_tokens: self.peak, thinking }
    }
}

fn status() -> MutexGuard<'static, Status> {
    STATUS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 使用者送出新的訊息：清掉上一回合的狀態。
pub fn reset() {
    *status() = Status::new();
}

pub fn snapshot() -> Snapshot {
    status().snapshot(Instant::now())
}

/// 壓縮期間持有；完成、失敗或中斷（future 被丟棄）時，進度列都恢復原樣。
#[must_use]
pub struct Compacting(());

/// 開始壓縮：進度列改顯示壓縮中。
pub fn compacting() -> Compacting {
    *COMPACTING.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    Compacting(())
}

impl Drop for Compacting {
    fn drop(&mut self) {
        *COMPACTING.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

/// 這次壓縮已進行的時間；沒有在壓縮時為 `None`。
pub fn compacting_for() -> Option<Duration> {
    COMPACTING.lock().unwrap_or_else(PoisonError::into_inner).map(|start| start.elapsed())
}

/// 呼叫模型一次，每個串流事件交給 `observe`；`record`（互動模式的主迴圈）為真時另外記錄串流狀態。
/// 結果與 `model.generate` 相同。
pub(crate) async fn generate(
    model: &Arc<dyn Model>,
    prompt: &str,
    tools: Vec<Value>,
    record: bool,
    observe: &(dyn Fn(&Value) + Send + Sync),
) -> anyhow::Result<Generation> {
    let result = model
        .generate_with_events(prompt, Some(tools), &mut |event| {
            observe(&event);
            if record {
                status().observe(&event, Instant::now());
            }
        })
        .await;
    if !record {
        return result;
    }
    let usage = result.as_ref().ok().and_then(|g| g.usage).map(|u| u.output_tokens);
    status().finish(result.is_ok(), usage, Instant::now());
    result
}

#[cfg(test)]
mod tests;
