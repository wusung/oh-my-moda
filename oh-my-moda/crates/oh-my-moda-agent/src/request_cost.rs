//! 會話中每次請求的計價用量（D-238、D-279、D-324）。

use crate::history::{estimate_tokens, thinking_tokens, HistoryEntry};
use oh_my_moda_config::price_table::ModelUsage;
use oh_my_moda_model::traits::Usage;

/// 一次請求的計價用量。快取寫入沒有細分時全部以 5 分鐘計。
pub fn request_usage(usage: &Usage) -> ModelUsage {
    ModelUsage {
        input_tokens: usage.input_tokens,
        output_tokens: usage.output_tokens,
        cache_read_tokens: usage.cache_read_input_tokens,
        cache_write_tokens: usage.cache_creation_input_tokens,
        cache_write_1h_tokens: usage.cache_creation.ephemeral_1h_input_tokens.min(usage.cache_creation_input_tokens),
        long_prompt: None,
    }
}

/// 會話中一次請求的用量。
#[derive(Debug, Clone, PartialEq)]
pub struct RequestUsage {
    pub usage: ModelUsage,
    /// 端點沒有回報，以對話文字估算。
    pub estimated: bool,
}

/// 逐次列出會話中每個請求的用量（REQ-081 FR-081-11）；`/usage`、breakdown 與狀態列共用。
///
/// 端點有回報 token 時只採端點數字。沒有回報時（含只記了耗時、token 全為 0 的紀錄，D-324）
/// 以前一次回覆之後的內容估算輸入，以回覆內容估算輸出。結尾沒有回覆的內容自成一筆估算。
pub fn history_requests(entries: &[HistoryEntry]) -> Vec<RequestUsage> {
    let mut requests = Vec::new();
    let mut unanswered = 0;
    for entry in entries {
        match entry {
            HistoryEntry::User { text } | HistoryEntry::Injected { text } => unanswered += estimate_tokens(text),
            HistoryEntry::ToolResult { content, .. } => unanswered += estimate_tokens(content),
            HistoryEntry::Assistant { usage, text, tool_calls, thinking } => {
                let input = std::mem::take(&mut unanswered);
                if let Some(reported) = usage.as_ref().filter(|usage| usage.has_tokens()) {
                    requests.push(RequestUsage { usage: request_usage(reported), estimated: false });
                } else {
                    let calls = tool_calls.iter().map(|call| estimate_tokens(&call.arguments.to_string()));
                    push_estimate(&mut requests, input, estimate_tokens(text) + thinking_tokens(thinking) + calls.sum::<u64>());
                }
            }
        }
    }
    push_estimate(&mut requests, unanswered, 0);
    requests
}

fn push_estimate(requests: &mut Vec<RequestUsage>, input_tokens: u64, output_tokens: u64) {
    if input_tokens + output_tokens > 0 {
        let usage = ModelUsage { input_tokens, output_tokens, ..Default::default() };
        requests.push(RequestUsage { usage, estimated: true });
    }
}

#[cfg(test)]
mod tests;
