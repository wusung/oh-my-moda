//! `/compact` 入口（REQ-310 裁決 2、6、7、9）。摘要請求沿用主請求的 loop 組法；
//! 成功後才寫入會話紀錄並換掉有效歷史；重新讀取專案指示檔由呼叫端以 `reload_claude_md` 觸發。

use super::{Agent, AgenticLoop};
use crate::compact::auto;
use crate::compact::{self, CompactError, CompactOutcome, SummaryBudget, SummaryRequest};
use crate::history::{boundary_line, estimate_tokens, entry_tokens, HistoryEntry};
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use oh_my_moda_model::traits::{Generation, Model};
use std::future::Future;
use std::time::Instant;
use uuid::Uuid;

/// 以 `AgenticLoop` 發出摘要請求；歷史由 `entries` 直接換掉，不經 `inject_history` 的預算截斷。
struct LoopSummary {
    loop_: AgenticLoop,
}

impl SummaryRequest for LoopSummary {
    fn request(&mut self, entries: &[HistoryEntry], prompt: &str) -> impl Future<Output = Result<Generation, anyhow::Error>> {
        self.loop_.history = entries.iter().map(HistoryEntry::to_generation).collect();
        self.loop_.request_compaction(prompt)
    }
}

/// 用過的工具名稱（依紀錄順序，去重與排序在 `continuation_text` 內完成）。
fn tool_names(entries: &[HistoryEntry]) -> Vec<String> {
    entries
        .iter()
        .flat_map(|e| match e {
            HistoryEntry::Assistant { tool_calls, .. } => tool_calls.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .collect()
}

impl Agent {
    /// 手動壓縮（`/compact [指示]`）。沒有紀錄或沒有對話 → `NoMessages`，不送請求。
    pub async fn compact(&self, instructions: Option<&str>) -> Result<CompactOutcome, CompactError> {
        let recorder = self.history_recorder.clone().ok_or(CompactError::NoMessages)?;
        let started = Instant::now();
        let entries = recorder.snapshot();
        let pre_tokens: u64 = entries.iter().map(entry_tokens).sum();
        let session_id = self.session_id.unwrap_or_else(Uuid::new_v4).to_string();
        let scratchpad = self.scratchpad_for_run(&session_id);
        let loop_ = self.new_loop(&session_id, &scratchpad).await;
        let window = self.model.context_window().await.map_or(ASSUMED_CONTEXT_WINDOW, u64::from);
        let base = loop_.compaction_base_tokens();
        let budget = SummaryBudget::new(window, base, auto::measure(&entries, 0, base).scale());
        let mut req = LoopSummary { loop_ };
        let summary = compact::summarize(entries, instructions, &budget, &mut req).await?;
        let tools = tool_names(&recorder.full_snapshot());
        let transcript = recorder.transcript_path().map(|p| p.display().to_string());
        let text = compact::continuation_text(&summary.text, &tools, transcript.as_deref());
        let post_tokens = estimate_tokens(&text);
        let duration_ms = started.elapsed().as_millis() as u64;
        let boundary = boundary_line(pre_tokens, post_tokens, duration_ms, summary.usage);
        recorder
            .commit_compaction(text, boundary)
            .map_err(|e| CompactError::Failed(format!("could not write session record: {e}")))?;
        Ok(CompactOutcome { summary: summary.text, pre_tokens, post_tokens, duration_ms, usage: summary.usage })
    }

    /// 壓縮成功後重新讀取專案指示檔（REQ-310 裁決 9）。
    pub fn reload_claude_md(&mut self) {
        self.load_claude_md();
    }
}
