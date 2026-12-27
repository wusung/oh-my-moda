//! 即時顯示的回覆（REQ-315 FR-315-07）：收到的文字、已確定但還沒寫出的列，以及暫時區。
//!
//! 收到文字的一方只更新這裡的狀態；寫到終端由底部區負責（`bottom_bar::live`），因此重繪頻率
//! 與收到幾段文字無關。鎖的順序固定為底部區、再來是這裡。
//!
//! 寫進對話區的內容串起來，與 `render::assistant_block` 一次印出的逐位元組相同。

use crate::bottom_bar;
use crate::markdown::MarkdownStream;
use oh_my_moda_agent::live_reply::ReplyEvent;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// 暫時區重新排版的最短間隔。
const REFRESH: Duration = Duration::from_millis(100);
/// 未確定的原文超過這個長度時，暫時區只轉換最後一段。顯示幾列由底部區決定。
const PREVIEW_BYTES: usize = 16 * 1024;

static LIVE: Mutex<Option<Live>> = Mutex::new(None);
/// 這一則的開頭收到時不能即時顯示：之後終端放大也不從中間開始，整則在收完後印出。
static SKIPPED: AtomicBool = AtomicBool::new(false);

struct Live {
    stream: MarkdownStream,
    /// 已收到的原文，用來確認與最後的回覆相同。
    source: String,
    /// 已確定、還沒寫進對話區的列。
    rows: Vec<String>,
    /// 已寫出或即將寫出第一列。
    started: bool,
    preview: Vec<String>,
    /// 上次排版暫時區的時間；`None` 為內容或寬度已變。
    refreshed: Option<Instant>,
    changed: bool,
    width: usize,
}

/// 一次重繪的內容。
#[derive(Default)]
pub(crate) struct Frame {
    /// 接著寫進對話區的文字，每列都以換行結尾。
    pub rows: String,
    pub preview: Vec<String>,
}

fn live() -> MutexGuard<'static, Option<Live>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 處理 agent 送來的事件（`oh_my_moda_agent::live_reply`）。
pub(crate) fn on_event(event: ReplyEvent) -> bool {
    match event {
        ReplyEvent::Text(text) => {
            push(text);
            false
        }
        ReplyEvent::End(reply) => finish(reply),
        /// 連線中斷且即將重送：清掉未寫出的暫時區；若列已寫出，其後印一行
        /// `(connection lost; response restarted)`（AC-168-35）。
        ReplyEvent::Restarted => {
            restart();
            false
        }
    }
}

/// 回合被中斷：已收到的文字轉成正式的列。
pub(crate) fn settle() {
    finish(None);
}

/// 連線中斷即將重送：清掉暫時區與未寫出的列；若已寫出列，其後印一行
/// `(connection lost; response restarted)`（AC-168-35）。
pub(crate) fn restart() {
    bottom_bar::finish_live(|| {
        let Some(mut live) = live().take() else { return String::new() };
        if live.started && !live.rows.is_empty() {
            let rows = std::mem::take(&mut live.rows);
            format!("{}\n(connection lost; response restarted)\n", rows.join("\n"))
        } else {
            String::new()
        }
    });
    // 重設為新的 Live 狀態，準備接收新回覆；暫時區已由 finish_live 的 take() 丟棄。
    *live() = Some(Live::new());
}

fn push(text: &str) {
    let mut state = live();
    if state.is_none() && (SKIPPED.load(Ordering::SeqCst) || !bottom_bar::can_show_live()) {
        SKIPPED.store(true, Ordering::SeqCst);
        return;
    }
    state.get_or_insert_with(Live::new).push(text);
}

/// 結束目前的回覆；回傳整份 `reply` 是否已顯示。
fn finish(reply: Option<&str>) -> bool {
    SKIPPED.store(false, Ordering::SeqCst);
    if live().is_none() {
        return false;
    }
    let mut complete = false;
    bottom_bar::finish_live(|| {
        let Some(mut live) = live().take() else { return String::new() };
        complete = reply.is_some_and(|reply| live.complete(reply));
        live.close(complete)
    });
    complete
}

/// 目前要顯示的內容。
pub(crate) fn frame(width: usize) -> Frame {
    let mut state = live();
    let Some(live) = state.as_mut() else { return Frame::default() };
    live.resize(width);
    live.refresh(Instant::now());
    Frame { rows: live.take_rows(), preview: live.preview.clone() }
}

/// 只取已確定的列。
pub(crate) fn take_rows() -> String {
    live().as_mut().map(Live::take_rows).unwrap_or_default()
}

impl Live {
    fn new() -> Self {
        Self {
            stream: MarkdownStream::for_stdout(),
            source: String::new(),
            rows: Vec::new(),
            started: false,
            preview: Vec::new(),
            refreshed: None,
            changed: false,
            width: oh_my_moda_agent::prompt_text::width(),
        }
    }

    fn push(&mut self, text: &str) {
        self.source.push_str(text);
        let rows = self.stream.push(text);
        self.changed = true;
        if !rows.is_empty() {
            self.refreshed = None; // 確定的列不能同時留在暫時區
            self.rows.extend(rows);
        }
    }

    fn resize(&mut self, width: usize) {
        if self.width != width {
            self.width = width;
            self.stream.set_width(width);
            (self.changed, self.refreshed) = (true, None);
        }
    }

    /// 內容有變，而且距離上次夠久時，重新排版暫時區。
    fn refresh(&mut self, now: Instant) {
        if !self.changed || self.refreshed.is_some_and(|at| now < at + REFRESH) {
            return;
        }
        (self.changed, self.refreshed) = (false, Some(now));
        let mut preview = self.stream.preview(PREVIEW_BYTES);
        if !self.started && self.rows.is_empty() && !preview.is_empty() {
            preview[0].insert_str(0, &bullet());
            preview.insert(0, String::new());
        }
        self.preview = preview;
    }

    /// 取出已確定的列；第一列之前空一列並加上 `● `。
    fn take_rows(&mut self) -> String {
        if self.rows.is_empty() {
            return String::new();
        }
        let rows = std::mem::take(&mut self.rows).join("\n");
        let head = if std::mem::replace(&mut self.started, true) { String::new() } else { format!("\n{}", bullet()) };
        format!("{head}{rows}\n")
    }

    /// 補上 `reply` 還沒收到的部分；`reply` 與已收到的文字不符，或沒有可見的文字時回傳 `false`。
    fn complete(&mut self, reply: &str) -> bool {
        let Some(rest) = reply.strip_prefix(self.source.as_str()) else { return false };
        if !rest.is_empty() {
            self.push(rest);
        }
        !self.source.trim().is_empty()
    }

    /// 剩下的列，結尾空一列。沒有任何列時，只有 `complete` 才印出 `● `（與一次印出相同）。
    fn close(mut self, complete: bool) -> String {
        let stream = std::mem::replace(&mut self.stream, MarkdownStream::for_stdout());
        self.rows.extend(stream.finish());
        if self.rows.is_empty() && !self.started {
            return if complete { format!("\n{}\n\n", bullet()) } else { String::new() };
        }
        format!("{}\n", self.take_rows())
    }
}

/// 回覆第一列的開頭（FR-207-02）。
fn bullet() -> String {
    format!("{} ", oh_my_moda_agent::bullet_glyph())
}

#[cfg(test)]
mod tests;
