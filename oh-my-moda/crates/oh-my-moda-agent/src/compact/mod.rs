//! `/compact` 與以模型摘要壓縮對話（REQ-310 批次 1）。
//!
//! 流程（[`summarize`]）：摘要請求 → 解析 `<summary>` → 超限時丟最舊回合重送（最多 3 次）。
//! 寫入會話紀錄與套用壓縮由 `HistoryRecorder` 負責；此模組不碰檔案。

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

/// 對 `entries` 產生摘要。超限時丟最舊回合後重送；回覆格式不符時重試一次後採用全文。
/// 用量為所有成功回應的加總（含格式重試）。
pub async fn summarize<R: SummaryRequest>(
    mut entries: Vec<HistoryEntry>,
    instructions: Option<&str>,
    req: &mut R,
) -> Result<Summary, CompactError> {
    if entries.is_empty() {
        return Err(CompactError::NoMessages);
    }
    let prompt = summary_request(instructions);
    let mut overflow_rounds = 0usize;
    let mut format_retry_used = false;
    let mut usage: Option<Usage> = None;
    loop {
        let generation = match req.request(&entries, &prompt).await {
            Ok(g) => g,
            Err(e) if oh_my_moda_model::context_overflow::is_overflow(&e) => {
                match drop_oldest_turn(&entries) {
                    Some(range) if overflow_rounds + 1 < MAX_SUMMARY_REQUESTS => {
                        entries.drain(range);
                        overflow_rounds += 1;
                        continue;
                    }
                    _ => return Err(CompactError::CannotReduce),
                }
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
            output_tokens: x.output_tokens + y.output_tokens,
            api_duration_ms: x.api_duration_ms + y.api_duration_ms,
            stop_reason: y.stop_reason,
        }),
    }
}

#[cfg(test)]
mod tests;
