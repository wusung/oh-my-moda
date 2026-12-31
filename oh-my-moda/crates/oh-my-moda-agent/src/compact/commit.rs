//! 摘要成功後的寫入（REQ-310 裁決 3、4）：組接續內容、寫 `compact_boundary` 與摘要兩行。
//! 手動與自動壓縮都呼叫這裡；寫入成功後才由呼叫端換掉有效歷史（FR-310-23）。

use super::{continuation_text, CompactError, Summary};
use crate::history::{boundary_line, estimate_tokens, HistoryEntry, HistoryRecorder};
use oh_my_moda_model::traits::Usage;
use std::time::Instant;

/// 中途壓縮時附在接續內容最後的一句（裁決 3）。手動壓縮不加。
pub const MID_TURN_INSTRUCTION: &str =
    "Continue the original task directly from where it stopped. Do not start over, and do not repeat steps that are already done.";

/// 寫入後的結果（事件與 `CompactOutcome` 共用）。
#[derive(Debug, Clone)]
pub struct Committed {
    /// 寫入的接續內容（同時是下一次請求的摘要訊息）。
    pub text: String,
    pub pre_tokens: u64,
    pub post_tokens: u64,
    pub duration_ms: u64,
    pub usage: Option<Usage>,
    /// 壓縮後附回的即時狀態（檔案、技能、待辦、計畫、背景工作、子代理）；
    /// 摘要成功寫入後以 `HistoryEntry::Injected` 再記一筆（lead 裁決 1）。
    pub carried: Option<String>,
}

/// 用過的工具名稱（依紀錄順序；去重與排序在 `continuation_text` 內完成）。
pub fn tool_names(entries: &[HistoryEntry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|e| match e {
            HistoryEntry::Assistant { tool_calls, .. } => tool_calls.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .collect()
}

/// 組接續內容並寫入會話紀錄。`pre_tokens` 為摘要前歷史的估算；`trigger` 為 `manual` 或 `auto`。
/// `keep`：紀錄末端保留、不進入摘要的筆數（手動與既有自動壓縮傳 0）。
pub fn commit_summary(
    recorder: &HistoryRecorder,
    summary: &Summary,
    pre_tokens: u64,
    started: Instant,
    trigger: &str,
    mid_turn: bool,
    keep: usize,
    carried: Option<String>,
) -> Result<Committed, CompactError> {
    let tools = tool_names(&recorder.full_snapshot());
    let transcript = recorder.transcript_path().map(|p| p.display().to_string());
    let extra = mid_turn.then_some(MID_TURN_INSTRUCTION);
    let text = continuation_text(&summary.text, &tools, transcript.as_deref(), extra);
    let post_tokens = estimate_tokens(&text) + carried.as_ref().map(|t| estimate_tokens(t)).unwrap_or(0);
    let duration_ms = started.elapsed().as_millis() as u64;
    let boundary = boundary_line(pre_tokens, post_tokens, duration_ms, summary.usage, trigger, keep);
    recorder
        .commit_compaction(text.clone(), boundary, keep)
        .map_err(|e| CompactError::Failed(format!("could not write session record: {e}")))?;
    // 壓縮成功之後才附回即時狀態（lead 裁決 1）。
    if let Some(c) = &carried {
        recorder.record(HistoryEntry::Injected { text: c.clone() });
    }
    Ok(Committed { text, pre_tokens, post_tokens, duration_ms, usage: summary.usage, carried })
}
