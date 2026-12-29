//! 自動壓縮的判斷（REQ-310 FR-310-04～09）：門檻、用量換算、反覆壓縮。
//!
//! 全部為純函式或小型狀態結構；不碰檔案、網路或迴圈狀態。

use crate::history::{entry_tokens, HistoryEntry};
use oh_my_moda_config::autocompact_window::{parse_window, AutocompactWindow};
use oh_my_moda_model::traits::Usage;

/// 門檻的保留量（FR-310-07；ommd 自訂，對應 CC 在 1M 時的 967K）。
pub const RESERVED_TOKENS: u64 = 33_000;
/// 小窗口的門檻比例（FR-310-07；ommd 自訂）。
pub const THRESHOLD_PERCENT: u64 = 70;
/// 壓縮後這麼多次主請求內又達門檻，計為一次反覆壓縮（FR-310-09）。
pub const THRASH_WINDOW: u32 = 3;
/// 連續反覆壓縮達此次數即停止（FR-310-09）。
pub const THRASH_LIMIT: u8 = 3;

/// 反覆壓縮停止時的錯誤訊息（英文；裁決 8）。
pub const THRASH_MESSAGE: &str = "Autocompact is thrashing: the context was full again within 3 requests after each of 3 consecutive compactions. A large file or tool output may be the cause; read files in parts, or use /clear.";

/// 設定值轉成視窗設定（FR-310-07）。空字串、無法解析的值視為 `auto`（整個窗口）。
pub fn window_setting(value: &str) -> AutocompactWindow {
    parse_window(value).unwrap_or(AutocompactWindow::Auto)
}

/// 有效視窗 `eff`（FR-310-07）；`None` 表示關閉（`0`／`disabled`）。
pub fn effective_window(setting: AutocompactWindow, window: u64) -> Option<u64> {
    setting.effective_tokens(window)
}

/// 壓縮觸發門檻：`max(eff − 33,000, eff × 70%)`，`eff` 為有效視窗。
pub fn threshold(eff: u64) -> u64 {
    eff.saturating_sub(RESERVED_TOKENS).max(eff * THRESHOLD_PERCENT / 100)
}

/// 摘要請求超限時的縮短目標（裁決 10，只看模型窗口，不看使用者的視窗設定）。
pub fn shrink_limit(window: u64) -> u64 {
    threshold(window)
}

/// 用量換算結果（裁決 5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measure {
    /// 純估算值（歷史＋新增＋基底）。
    pub estimated: u64,
    /// 用量判斷值：有回報時為「最後回報用量＋之後的估算＋新增」，否則等於 `estimated`。
    pub actual: u64,
}

impl Measure {
    /// 實際／估算比例，下限為 1；估算為 0 時為 1。估算偏低（例如中文）時大於 1，用來放大各段的估算。
    /// 不得小於 1：2a 仍有 32,000 預算，送出的歷史可能遠小於全文估算，比例小於 1 會讓縮短失效。
    pub fn scale(&self) -> f64 {
        if self.estimated == 0 {
            1.0
        } else {
            (self.actual as f64 / self.estimated as f64).max(1.0)
        }
    }
}

/// `input + cache_creation + cache_read + output`；輸入三項合計為 0 視為沒有回報。
fn reported_total(u: &Usage) -> Option<u64> {
    let input = u.input_tokens + u.cache_creation_input_tokens + u.cache_read_input_tokens;
    (input > 0).then(|| input + u.output_tokens)
}

/// 量測有效歷史 `entries` 的用量（FR-310-05）。
/// - `extra`：本次新增訊息的估算（回合開始的新訊息、`earlier_prompts`）。
/// - `base`：system prompt 與工具定義的估算；只在沒有回報時計入 `actual`，有回報時已在回報值內。
/// `entries` 應為 `HistoryRecorder::snapshot()`，壓縮點之前的用量因此不會被採用。
pub fn measure(entries: &[HistoryEntry], extra: u64, base: u64) -> Measure {
    let entry_est: u64 = entries.iter().map(entry_tokens).sum();
    let estimated = entry_est + extra + base;
    let reported = entries.iter().enumerate().rev().find_map(|(i, e)| match e {
        HistoryEntry::Assistant { usage: Some(u), .. } => reported_total(u).map(|total| (i, total)),
        _ => None,
    });
    let actual = match reported {
        Some((i, total)) => {
            let tail: u64 = entries[i + 1..].iter().map(entry_tokens).sum();
            total + tail + extra
        }
        None => estimated,
    };
    Measure { estimated, actual }
}

/// 反覆壓縮的狀態（裁決 8）。以一個回合為單位，`since` 為 `None` 表示本回合還沒壓縮過。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThrashGuard {
    count: u8,
    since: Option<u32>,
}

/// 達門檻時的判斷結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Compact,
    Thrashing,
}

impl ThrashGuard {
    /// 送出一次主請求（壓縮後才計數）。
    pub fn main_request_sent(&mut self) {
        if let Some(n) = self.since.as_mut() {
            *n = n.saturating_add(1);
        }
    }

    /// 壓縮成功後呼叫。
    pub fn compacted(&mut self) {
        self.since = Some(0);
    }

    /// 檢查時達門檻：壓縮後 3 次主請求內又達門檻計 1 次，超過 3 次則歸零；第一次壓縮（`since` 為 `None`）不計。
    pub fn on_threshold(&mut self) -> Verdict {
        match self.since {
            Some(n) if n <= THRASH_WINDOW => self.count += 1,
            _ => self.count = 0,
        }
        if self.count >= THRASH_LIMIT {
            Verdict::Thrashing
        } else {
            Verdict::Compact
        }
    }
}

#[cfg(test)]
mod tests;
