//! `/compact` 與以模型摘要壓縮對話（REQ-310 批次 1）。
//!
//! 流程（[`summarize`]）：摘要請求 → 解析 `<summary>` → 超限時丟最舊回合重送（最多 3 次）。
//! 寫入會話紀錄與套用壓縮由 `HistoryRecorder` 負責；此模組不碰檔案。

mod prompt;
mod response;
mod shrink;

pub use prompt::{continuation_text, summary_request};
pub use response::{extract_summary, strip_analysis};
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
    /// 被採用的那次摘要請求的用量。
    pub usage: Option<Usage>,
}

/// 壓縮失敗的訊息（與 REQ-310「失敗」一節一致）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactError {
    NoMessages,
    Failed(String),
    CannotReduce,
}

impl std::fmt::Display for CompactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CompactError::NoMessages => write!(f, "Error: No messages to compact"),
            CompactError::Failed(reason) => write!(f, "Error during compaction: {reason}"),
            CompactError::CannotReduce => {
                write!(f, "Compaction failed · conversation could not be reduced below the context limit")
            }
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
    loop {
        let generation = match req.request(&entries, &prompt).await {
            Ok(g) => g,
            Err(e) if oh_my_moda_model::context_overflow::is_overflow(&e) => {
                match drop_oldest_turn(&entries) {
                    Some(n) if overflow_rounds + 1 < MAX_SUMMARY_REQUESTS => {
                        entries.drain(..n);
                        overflow_rounds += 1;
                        continue;
                    }
                    _ => return Err(CompactError::CannotReduce),
                }
            }
            Err(e) => return Err(CompactError::Failed(e.to_string())),
        };
        let body = strip_analysis(&generation.text);
        if body.trim().is_empty() {
            let reason = if generation.tool_calls.is_empty() {
                "model returned an empty response"
            } else {
                "model returned tool calls instead of a summary"
            };
            return Err(CompactError::Failed(reason.to_string()));
        }
        match extract_summary(&generation.text) {
            Some(text) if !text.trim().is_empty() => {
                return Ok(Summary { text, usage: generation.usage });
            }
            Some(_) => return Err(CompactError::Failed("model returned an empty summary".to_string())),
            None if !format_retry_used => {
                format_retry_used = true;
                continue;
            }
            None => return Ok(Summary { text: body.trim().to_string(), usage: generation.usage }),
        }
    }
}

#[cfg(test)]
mod tests;
