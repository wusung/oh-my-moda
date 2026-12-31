//! `/compact` 與以模型摘要壓縮對話（REQ-310 批次 1）。
//!
//! 流程（[`summarize`]）：摘要請求 → 解析 `<summary>` → 超限時丟最舊回合重送（最多 3 次）。
//! 寫入會話紀錄與套用壓縮由 `HistoryRecorder` 負責；此模組不碰檔案。

pub mod auto;
pub(crate) mod carry;
pub mod commit;
pub mod events;
mod prompt;
mod response;
mod shrink;

pub use prompt::{continuation_text, summary_request};
pub use response::{extract_summary, is_unclosed_analysis, strip_analysis, unclosed_summary_tail};
pub use shrink::drop_oldest_turn;

use crate::history::HistoryEntry;
use oh_my_moda_model::traits::{Generation, Usage};
use std::future::Future;

/// 上下文超限時摘要請求的最大次數（含第一次，裁決 5）。
pub const MAX_SUMMARY_REQUESTS: usize = 3;

/// `DISABLE_COMPACT` 是否停用 `/compact`（FR-310-10）。
pub fn disabled() -> bool {
    oh_my_moda_config::env::lookup_env("DISABLE_COMPACT").is_some_and(|v| crate::unchecked_action::is_truthy(Some(&v)))
}

/// 壓縮結果（摘要與用量）；寫入紀錄由呼叫端完成。
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub text: String,
    /// 所有成功回應（含格式重試）的用量加總。
    pub usage: Option<Usage>,
}

/// 手動壓縮的結果（FR-310-01；壓縮前後 token 與耗時寫入 `compact_boundary`）。
#[derive(Debug, Clone, PartialEq)]
pub struct CompactOutcome {
    pub summary: String,
    pub pre_tokens: u64,
    pub post_tokens: u64,
    pub duration_ms: u64,
    pub usage: Option<Usage>,
}

/// 壓縮失敗的訊息（與 REQ-310「失敗」一節一致）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactError {
    NoMessages,
    Failed(String),
    CannotReduce,
    /// 使用者以 Ctrl+C 中止；對話與紀錄不變（FR-310-25）。
    Interrupted,
    /// `DISABLE_COMPACT`：`/compact` 不送請求（REQ-310 FR-310-10、AC-310-21）。
    Disabled,
    /// `PreCompact` hook 擋下；內容為要顯示的完整訊息。
    Blocked(String),
}

impl std::fmt::Display for CompactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompactError::NoMessages => write!(f, "Error: No messages to compact"),
            CompactError::Failed(reason) => write!(f, "Error during compaction: {reason}"),
            CompactError::CannotReduce => {
                write!(f, "Compaction failed · conversation could not be reduced below the context limit")
            }
            CompactError::Interrupted => write!(f, "Compaction interrupted"),
            CompactError::Disabled => write!(f, "/compact isn't available in this environment."),
            CompactError::Blocked(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CompactError {}

/// 發出摘要請求的抽象（由 Agent 以真正的模型實作；測試以假實作）。
pub trait SummaryRequest {
    /// `entries` 為送給模型的歷史，`prompt` 為附加在最後的摘要指示。
    fn request(
        &mut self,
        entries: &[HistoryEntry],
        prompt: &str,
    ) -> impl Future<Output = Result<Generation, anyhow::Error>>;
}

/// 摘要請求的長度預算（裁決 10；lead 審查 1、2）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SummaryBudget {
    /// 模型窗口：第一次送出前，大小超過它才縮短。
    pub window: u64,
    /// 縮短的目標（[`auto::shrink_limit`]，只看模型窗口）。
    pub limit: u64,
    /// system prompt 與工具定義的估算（不屬於歷史）。
    pub base_tokens: u64,
    /// 實際／估算比例（由 [`auto::measure`] 得出）：估算偏低時放大各段的大小。
    pub scale: f64,
}

impl SummaryBudget {
    /// 依模型窗口建立預算；`scale` 由呼叫端的 `Measure::scale()` 提供。
    pub fn new(window: u64, base_tokens: u64, scale: f64) -> Self {
        Self { window, limit: auto::shrink_limit(window), base_tokens, scale }
    }

    /// 不縮短的預算（測試與不需要長度控制的呼叫端）。
    pub fn unbounded() -> Self {
        Self { window: u64::MAX, limit: u64::MAX, base_tokens: 0, scale: 1.0 }
    }

    /// 基底（system prompt 與工具定義）校準後的大小；不能丟，所以不參與減半。
    pub fn base_size(&self) -> u64 {
        (self.base_tokens as f64 * self.scale).ceil() as u64
    }

    /// 歷史（`entries`）校準後的大小。
    pub fn history_size(&self, entries: &[HistoryEntry]) -> u64 {
        let estimated: u64 = entries.iter().map(crate::history::entry_tokens).sum();
        (estimated as f64 * self.scale).ceil() as u64
    }

    /// 送出 `entries` 時的大小（校準後）：基底＋歷史。
    pub fn size(&self, entries: &[HistoryEntry]) -> u64 {
        self.base_size() + self.history_size(entries)
    }
}

/// 丟最舊的完整回合，直到大小不大於 `cap`。回傳是否達到；沒有可丟的回合時為 `false`（已丟的部分保留）。
fn shrink_to(entries: &mut Vec<HistoryEntry>, budget: &SummaryBudget, cap: u64) -> bool {
    while budget.size(entries) > cap {
        match drop_oldest_turn(entries) {
            Some(range) => {
                entries.drain(range);
            }
            None => return false,
        }
    }
    true
}

/// 對 `entries` 產生摘要。
/// - 第一次送出前：大小超過窗口 → 丟最舊完整回合到不大於 `limit`。
/// - 超限後：每次重送丟到不大於前一次大小的一半；沒有可丟的回合、或 3 次都超限 → `CannotReduce`。
/// - 回覆格式不符時重試一次後採用全文。用量為所有成功回應的加總（含格式重試）。
/// - 有丟棄時在 stderr 印一行（只計摘要請求；原文仍在會話紀錄中）。
pub async fn summarize<R: SummaryRequest>(
    mut entries: Vec<HistoryEntry>,
    instructions: Option<&str>,
    budget: &SummaryBudget,
    req: &mut R,
) -> Result<Summary, CompactError> {
    if entries.is_empty() {
        return Err(CompactError::NoMessages);
    }
    let total = entries.len();
    let prompt = summary_request(instructions);
    if budget.size(&entries) > budget.window {
        shrink_to(&mut entries, budget, budget.limit);
    }
    let mut sends = 0usize;
    let mut reported_dropped = 0usize;
    let mut format_retry_used = false;
    let mut usage: Option<Usage> = None;
    loop {
        let dropped = total - entries.len();
        if dropped > reported_dropped {
            reported_dropped = dropped;
            oh_my_moda_config::terminal_output::print(|| eprintln!("ommd: compact: {dropped} older message(s) left out of the summary request; the session record is unchanged"));
        }
        let history = budget.history_size(&entries);
        sends += 1;
        let generation = match req.request(&entries, &prompt).await {
            Ok(g) => g,
            Err(e) if oh_my_moda_model::context_overflow::is_overflow(&e) => {
                if sends >= MAX_SUMMARY_REQUESTS {
                    return Err(CompactError::CannotReduce);
                }
                // 只對歷史減半；基底丟不掉。丟到達不到目標也照樣重送，只有完全沒丟掉任何項目才放棄。
                let before = entries.len();
                shrink_to(&mut entries, budget, budget.base_size() + history / 2);
                if entries.len() == before {
                    return Err(CompactError::CannotReduce);
                }
                continue;
            }
            Err(e) => return Err(CompactError::Failed(e.to_string())),
        };
        usage = add_usage(usage, generation.usage);
        let body = strip_analysis(&generation.text);
        if body.trim().is_empty() {
            let reason = if generation.tool_calls.is_empty() {
                "model returned an empty response"
            } else {
                "model returned tool calls instead of a summary"
            };
            return Err(CompactError::Failed(reason.to_string()));
        }
        match extract_summary(&body) {
            Some(text) if !text.trim().is_empty() => return Ok(Summary { text, usage }),
            Some(_) => return Err(CompactError::Failed("model returned an empty summary".to_string())),
            None if !format_retry_used => {
                format_retry_used = true;
                continue;
            }
            None => {
                // 仍沒有配對的 summary：截斷的 summary 取其後文字；純分析不算摘要。
                if is_unclosed_analysis(&generation.text) {
                    return Err(CompactError::Failed("model returned an empty response".to_string()));
                }
                let text = unclosed_summary_tail(&body).unwrap_or_else(|| body.trim().to_string());
                if text.trim().is_empty() {
                    return Err(CompactError::Failed("model returned an empty summary".to_string()));
                }
                return Ok(Summary { text, usage });
            }
        }
    }
}

/// 兩次回應的用量加總；`None` 表示沒有用量資料。
pub fn add_usage(a: Option<Usage>, b: Option<Usage>) -> Option<Usage> {
    match (a, b) {
        (None, None) => None,
        (Some(x), None) | (None, Some(x)) => Some(x),
        (Some(x), Some(y)) => Some(Usage {
            input_tokens: x.input_tokens + y.input_tokens,
            cache_creation_input_tokens: x.cache_creation_input_tokens + y.cache_creation_input_tokens,
            cache_read_input_tokens: x.cache_read_input_tokens + y.cache_read_input_tokens,
            cache_creation: oh_my_moda_model::traits::CacheCreation {
                ephemeral_5m_input_tokens: x.cache_creation.ephemeral_5m_input_tokens + y.cache_creation.ephemeral_5m_input_tokens,
                ephemeral_1h_input_tokens: x.cache_creation.ephemeral_1h_input_tokens + y.cache_creation.ephemeral_1h_input_tokens,
            },
            output_tokens: x.output_tokens + y.output_tokens,
            api_duration_ms: x.api_duration_ms + y.api_duration_ms,
            stop_reason: y.stop_reason,
        }),
    }
}

#[cfg(test)]
mod tests;
