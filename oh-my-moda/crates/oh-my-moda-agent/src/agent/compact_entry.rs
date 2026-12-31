//! `/compact` 入口（REQ-310 裁決 2、6、7、9）。摘要請求沿用主請求的 loop 組法；
//! 成功後才寫入會話紀錄並換掉有效歷史；重新讀取專案指示檔由呼叫端以 `reload_claude_md` 觸發。

use super::Agent;
use crate::compact::auto;
use crate::compact::commit::commit_summary;
use crate::compact::{self, CompactError, CompactOutcome, SummaryBudget};
use crate::history::entry_tokens;
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use oh_my_moda_model::traits::Model;
use std::time::Instant;
use uuid::Uuid;

impl Agent {
    /// 手動壓縮（`/compact [指示]`）。`DISABLE_COMPACT` → `Disabled`；沒有紀錄或沒有對話 → `NoMessages`，皆不送請求。
    pub async fn compact(&self, instructions: Option<&str>) -> Result<CompactOutcome, CompactError> {
        if compact::disabled() {
            return Err(CompactError::Disabled);
        }
        let recorder = self.history_recorder.clone().ok_or(CompactError::NoMessages)?;
        let entries = recorder.snapshot();
        if entries.is_empty() {
            return Err(CompactError::NoMessages);
        }
        let started = Instant::now();
        let pre_tokens: u64 = entries.iter().map(entry_tokens).sum();
        let session_id = self.session_id.unwrap_or_else(Uuid::new_v4).to_string();
        let scratchpad = self.scratchpad_for_run(&session_id);
        let mut loop_ = self.new_loop(&session_id, &scratchpad).await;
        let window = self.model.context_window().await.map_or(ASSUMED_CONTEXT_WINDOW, u64::from);
        let base = loop_.compaction_base_tokens();
        let budget = SummaryBudget::new(window, base, auto::measure(&entries, 0, base).scale());
        // 只供 hook 取得會話檔路徑；摘要請求不經過紀錄器。
        loop_.history_recorder = Some(recorder.clone());
        let extra = loop_.pre_compact("manual", instructions).await.map_err(CompactError::Blocked)?;
        loop_.history_recorder = None;
        let instructions = [instructions.map(str::to_string), extra].into_iter().flatten().collect::<Vec<_>>().join("\n\n");
        let instructions = (!instructions.is_empty()).then_some(instructions);
        let summary = compact::summarize(entries, instructions.as_deref(), &budget, &mut loop_).await?;
        let carried = loop_.carried(&recorder, window);
        let done = commit_summary(&recorder, &summary, pre_tokens, started, "manual", false, 0, carried)?;
        Ok(CompactOutcome {
            summary: summary.text,
            pre_tokens: done.pre_tokens,
            post_tokens: done.post_tokens,
            duration_ms: done.duration_ms,
            usage: done.usage,
        })
    }

    /// 壓縮成功後重新讀取專案指示檔（REQ-310 裁決 9）。
    pub fn reload_claude_md(&self) {
        self.load_claude_md();
    }
}
