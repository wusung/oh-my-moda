//! 即時顯示模型回覆（REQ-315 FR-315-07）：把互動主迴圈收到的文字交給 UI，並避免同一份文字再印一次。
//!
//! UI 以 [`set_live_reply`] 登記；沒有登記或 UI 沒有顯示時，文字照舊在收完之後印出。
//! 一次模型呼叫只有一則回覆：呼叫結束、失敗或重新開始時，都以 [`ReplyEvent::End`] 收尾。

use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// 交給 UI 的事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyEvent<'a> {
    /// 收到的一段文字。
    Text(&'a str),
    /// 回覆結束。`Some` 是完整的文字；失敗或重新開始時為 `None`，已收到的文字要留在畫面。
    End(Option<&'a str>),
    /// 連線中斷且即將重送：已顯示的部分文字要清掉，並標示重新開始（AC-168-35）。
    Restarted,
}

/// 處理一個事件；`End` 時回傳整份回覆是否已顯示。
pub type LiveReply = fn(ReplyEvent) -> bool;

static UI: OnceLock<LiveReply> = OnceLock::new();
/// 已完整顯示、還沒被印出口取走的文字。
static SHOWN: Mutex<Option<String>> = Mutex::new(None);
static MUTED: AtomicBool = AtomicBool::new(false);

/// 登記即時顯示的函式。只有第一次有效。
pub fn set_live_reply(ui: LiveReply) {
    let _ = UI.set(ui);
}

fn shown() -> MutexGuard<'static, Option<String>> {
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 目前要接收事件的 UI。`enabled` 是互動模式的主迴圈；子代理與 `-p` 為否。
fn ui(enabled: bool) -> Option<LiveReply> {
    UI.get().copied().filter(|_| enabled && !MUTED.load(Ordering::SeqCst))
}

/// 開始呼叫模型。
pub(crate) fn begin(enabled: bool) {
    if ui(enabled).is_some() {
        *shown() = None;
    }
}

/// 一個 Anthropic SSE 事件。
pub(crate) fn observe(enabled: bool, event: &Value) {
    match event["type"].as_str() {
        // `Restarted` 不受 mute 影響：即使在 run() 期間靜默文字顯示，重新啟動訊息仍必須送到 UI（AC-168-35）。
        Some("_internal_retrying") => {
            if let Some(ui) = UI.get().copied().filter(|_| enabled) {
                ui(ReplyEvent::Restarted);
            }
        }
        _ => {
            let Some(ui) = ui(enabled) else { return };
            match event["type"].as_str() {
                // 重新請求會再開始一則訊息：先前的文字留下，新的回覆另起一則。
                Some("message_start") => {
                    ui(ReplyEvent::End(None));
                }
                Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
                    if let Some(text) = event["delta"]["text"].as_str() {
                        ui(ReplyEvent::Text(text));
                    }
                }
                _ => {}
            }
        }
    }
}

/// 模型呼叫結束；`text` 是完整的回覆，失敗時為 `None`。
pub(crate) fn end(enabled: bool, text: Option<&str>) {
    let Some(ui) = ui(enabled) else { return };
    if ui(ReplyEvent::End(text)) {
        *shown() = text.map(str::to_string);
    }
}

/// `text` 已即時顯示過，不要再印。每份文字只回報一次。
pub fn take_shown(text: &str) -> bool {
    shown().take_if(|shown| shown == text).is_some()
}

/// `text` 已由其他地方印出，呼叫端不要再印。
pub(crate) fn mark_shown(text: &str) {
    *shown() = Some(text.to_string());
}

/// `text` 已即時顯示時，改記為 `full` 已顯示並回傳 `true`；呼叫端負責印出多出的部分。
pub(crate) fn extend_shown(text: &str, full: &str) -> bool {
    let mut shown = shown();
    let hit = shown.as_deref() == Some(text);
    if hit {
        *shown = Some(full.to_string());
    }
    hit
}

/// 持有期間不即時顯示：收尾摘要會放進錯誤訊息，不能先顯示一次。
pub(crate) struct Muted(());

pub(crate) fn mute() -> Muted {
    MUTED.store(true, Ordering::SeqCst);
    Muted(())
}

impl Drop for Muted {
    fn drop(&mut self) {
        MUTED.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests;
