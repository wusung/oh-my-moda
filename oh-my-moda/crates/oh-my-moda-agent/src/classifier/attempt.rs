//! 分類器請求與空白回應的重問（D-105；FR-180-14、17）。
//!
//! 每個動作最多 [`MAX_ATTEMPTS`] 次請求。只有「請求正常結束、沒有文字或只有空白」才重問；
//! 重問後仍空白就回 [`ClassifierError::EmptyResponse`]，由呼叫端 fail-closed（FR-180-05）。
//! thinking 內容不參與判定，也不寫入 debug log，只記字元數。

use super::{classify_error, classify_text, Classifier, ClassifierError};
use oh_my_moda_model::thinking::ThinkingBlock;
use oh_my_moda_model::traits::Generation;
use std::time::Instant;
use tokio::time::timeout;

/// 每個動作的請求上限（第一次＋重問 1 次）。
const MAX_ATTEMPTS: u32 = 2;

/// 重問時加在 prompt 結尾的一行。
const RETRY_LINE: &str = "Your previous reply contained no answer. Reply now with exactly one word: allow or deny.";

/// 同一動作各次請求共用的 debug log 欄位。
pub(super) struct Action<'a> {
    pub session_id: &'a str,
    pub tool_name: &'a str,
    /// `summarize_args` 的鍵名摘要，不含參數值（NFR-180-04）。
    pub args_summary: &'a str,
}

impl Classifier {
    /// 送出分類請求，空白時重問一次；`Ok(true)` 為 allow，`Ok(false)` 為 deny。
    ///
    /// 等待都在本 future 內：使用者中斷時 future 被丟棄，不會送出第二次請求。
    pub(super) async fn ask(&self, prompt: &str, action: &Action<'_>) -> Result<bool, ClassifierError> {
        let mut attempt = 1;
        let mut result = self.ask_once(prompt, attempt, action).await;
        while attempt < MAX_ATTEMPTS && result == Err(ClassifierError::EmptyResponse) {
            attempt += 1;
            result = self.ask_once(&format!("{prompt}\n{RETRY_LINE}"), attempt, action).await;
        }
        result
    }

    /// 單次請求，各自計時（NFR-180-03）；起始與結果各寫一行 debug log。
    async fn ask_once(&self, prompt: &str, attempt: u32, action: &Action<'_>) -> Result<bool, ClassifierError> {
        let Action { session_id, tool_name, args_summary } = action;
        let context = format!("session={session_id} model={} attempt={attempt}", self.model_name);
        // 稽核：請求起始（對齊 CC 的 classifier_request_started + model=）。
        self.debug_log(&format!("classifier_request_started {context} tool={tool_name} args={args_summary}"));

        let started = Instant::now();
        let response = timeout(self.timeout, self.model.generate(prompt, None)).await;
        let duration_ms = started.elapsed().as_millis();
        if let Ok(Ok(generation)) = &response {
            crate::run_budget::record(&self.model_name, generation.usage.as_ref());
        }

        let (result, detail) = match response {
            Ok(Ok(generation)) if generation.text.trim().is_empty() => {
                (Err(ClassifierError::EmptyResponse), empty_detail(&generation))
            }
            Ok(Ok(generation)) => {
                let verdict = classify_text(&generation.text).ok_or(ClassifierError::ParseError);
                let detail = verdict.as_ref().err().map(|e| format!("error={e}")).unwrap_or_default();
                (verdict, detail)
            }
            Ok(Err(err)) => {
                let error = classify_error(&err);
                let detail = format!("error={error}");
                (Err(error), detail)
            }
            Err(_) => (Err(ClassifierError::Timeout), format!("error={}", ClassifierError::Timeout)),
        };
        let tag = match result {
            Ok(true) => "allow",
            Ok(false) => "deny",
            Err(_) => "error",
        };
        let separator = if detail.is_empty() { "" } else { " " };
        self.debug_log(&format!("classifier_request_{tag} {context}{separator}{detail} duration_ms={duration_ms}"));
        result
    }
}

/// 空白回應的診斷欄位（FR-180-17）；thinking 只記字元數。
fn empty_detail(generation: &Generation) -> String {
    let thinking_chars: usize = generation
        .thinking
        .iter()
        .map(|block| match block {
            ThinkingBlock::Thinking { thinking, .. } => thinking.chars().count(),
            // 加密資料，不是思考文字。
            ThinkingBlock::Redacted { .. } => 0,
            // 供應商輸出項目，不參與空白判定的字元數。
            ThinkingBlock::ProviderItems { .. } => 0,
        })
        .sum();
    let usage = generation.usage.unwrap_or_default();
    let stop_reason = usage.stop_reason.map_or("none", |r| r.as_str());
    format!(
        "error=empty_response stop_reason={stop_reason} thinking_chars={thinking_chars} output_tokens={}",
        usage.output_tokens
    )
}

#[cfg(test)]
mod tests;
