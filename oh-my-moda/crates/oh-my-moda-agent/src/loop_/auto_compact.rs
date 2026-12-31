//! 自動壓縮（REQ-310 FR-310-04～10、裁決 2、3、8、9、11、13）：在執行中的迴圈裡檢查、摘要、換掉 `messages`。
//! 呼叫點：回合開始（`start_user_turn` 之前）與回合中途（工具結果寫入之後、`push_mid_turn_messages` 之前）。
//! 子代理有自己的 `HistoryRecorder`（`subagent::transcript::recorded`），對話不進主對話；
//! 僅主對話顯示壓縮標籤與事件（見 `progress`、`emit_compact_event`）。

use super::AgenticLoop;
use crate::compact::auto::{self, Verdict};
use crate::compact::commit::commit_summary;
use crate::compact::{self, events, CompactError, SummaryBudget};
use crate::history::{estimate_tokens, HistoryEntry};
use oh_my_moda_config::autocompact_window::{read_auto_compact_enabled, settings_candidates, ASSUMED_CONTEXT_WINDOW};
use oh_my_moda_model::traits::Generation;
use std::time::Instant;

/// 一個回合內的自動壓縮狀態（裁決 8：以回合為單位；回合開始的壓縮也計）。
#[derive(Debug, Default)]
pub(crate) struct AutoCompactTurn {
    thrash: auto::ThrashGuard,
    /// 本回合已顯示過的 hook 訊息，避免重複顯示。
    pub(super) notes: Vec<String>,
    /// `PreCompact` hook 純文字輸出要併入下一次摘要的指示。
    pub(super) instructions: Option<String>,
}

impl AutoCompactTurn {
    /// 送出一次主請求時呼叫（反覆壓縮的計數）。
    pub(crate) fn main_request_sent(&mut self) {
        self.thrash.main_request_sent();
    }

    /// 超限重送前檢查是否反覆壓縮。
    pub(super) fn thrashing(&mut self) -> bool {
        self.thrash.on_threshold() == Verdict::Thrashing
    }

    /// 記錄本回合已顯示過的 hook 訊息；首次出現時記錄並回 true，之後同樣文字回 false。
    pub(super) fn first_note(&mut self, text: &str) -> bool {
        if self.notes.iter().any(|n| n == text) {
            return false;
        }
        self.notes.push(text.to_string());
        true
    }
}

/// 自動壓縮是否開啟：`DISABLE_AUTO_COMPACT`、`DISABLE_COMPACT`（兩者都關，FR-310-10）與頂層 `autoCompactEnabled: false` 都會關閉。
pub(crate) fn enabled() -> bool {
    let env_off = ["DISABLE_AUTO_COMPACT", "DISABLE_COMPACT"].iter().any(|name| {
        oh_my_moda_config::env::lookup_env(name).is_some_and(|v| crate::unchecked_action::is_truthy(Some(&v)))
    });
    let setting_off = read_auto_compact_enabled(&settings_candidates()) == Some(false);
    !env_off && !setting_off
}

/// 自動壓縮失敗的訊息（裁決 11）；`CannotReduce` 等其他錯誤沿用既有訊息。
fn failure(e: CompactError) -> anyhow::Error {
    match e {
        CompactError::Failed(reason) => {
            anyhow::anyhow!("Prompt is too long · automatic compaction failed: {reason}")
        }
        other => anyhow::anyhow!("{other}"),
    }
}

impl AgenticLoop {
    /// 送出主請求前的檢查（裁決 2）。`pending` 為回合開始時尚未寫入紀錄的新訊息（`earlier_prompts`＋`prompt`），
    /// 只用於估算；中途為 `None`。達門檻時摘要、寫入、換掉 `messages` 為 `[system, 接續內容]`，
    /// 之後重新載入指示檔（裁決 12）。回傳 `Err` 表示該回合以錯誤結束（裁決 11）。
    pub(crate) async fn auto_compact_before_request(
        &mut self,
        messages: &mut Vec<Generation>,
        pending: Option<&[String]>,
        mid_turn: bool,
    ) -> Result<(), anyhow::Error> {
        let Some(recorder) = self.history_recorder.clone() else { return Ok(()) };
        if !enabled() {
            return Ok(());
        }
        let entries = recorder.snapshot();
        if entries.is_empty() {
            return Ok(()); // 歷史是空的 → 直接略過，不查窗口
        }
        let window = self.model.context_window().await.map_or(ASSUMED_CONTEXT_WINDOW, u64::from);
        let setting = auto::window_setting(&self.settings.context.autocompact);
        let Some(eff) = auto::effective_window(setting, window) else { return Ok(()) };
        let pending_tokens: u64 = pending.unwrap_or_default().iter().map(|t| estimate_tokens(t) + 4).sum();
        let base = self.compaction_base_tokens();
        let measured = auto::measure(&entries, pending_tokens, base);
        if measured.actual < auto::threshold(eff) {
            return Ok(());
        }
        if self.auto_turn.thrash.on_threshold() == Verdict::Thrashing {
            anyhow::bail!("{}", auto::THRASH_MESSAGE);
        }

        let budget = SummaryBudget::new(window, base, measured.scale());
        // 手動與既有自動壓縮都不保留尾端（keep = 0），行為不變。
        // 回合開始：新訊息還沒寫入紀錄。中斷時 future 被丟棄，標記會留著，由中斷處理決定訊息的去向（FR-310-25）。
        recorder.set_compacting_at_start(!mid_turn);
        let result = self.compact_unless_blocked(messages, entries, mid_turn, budget).await;
        recorder.set_compacting_at_start(false);
        result
    }

    /// 先執行 `PreCompact` hook；被擋下時保留完整歷史，照常送出主請求。
    async fn compact_unless_blocked(
        &mut self,
        messages: &mut Vec<Generation>,
        entries: Vec<HistoryEntry>,
        mid_turn: bool,
        budget: SummaryBudget,
    ) -> Result<(), anyhow::Error> {
        match self.pre_compact("auto", None).await {
            Ok(instructions) => self.auto_turn.instructions = instructions,
            Err(message) => {
                self.note_compact_hook(&message);
                return Ok(());
            }
        }
        if self.auto_turn.thrash.on_threshold() == Verdict::Thrashing {
            anyhow::bail!(auto::THRASH_MESSAGE);
        }
        // 手動與既有自動壓縮都不保留尾端（keep = 0），行為不變。
        self.auto_compact_with_entries(messages, entries, 0, mid_turn, budget, Vec::new()).await
    }

    /// 共用壓縮步驟（replay 供自動壓縮與超限重送呼叫）。
    /// `entries` 為完整快照；`keep` 為末端保留、不進入摘要的筆數；
    /// `preserved` 為對應要保留的 `Generation`（可為空）。
    /// 成功後 `messages` 為 `[system, 接續內容, 保留的訊息…]`。
    pub(crate) async fn auto_compact_with_entries(
        &mut self,
        messages: &mut Vec<Generation>,
        entries: Vec<HistoryEntry>,
        keep: usize,
        mid_turn: bool,
        budget: SummaryBudget,
        preserved: Vec<Generation>,
    ) -> Result<(), anyhow::Error> {
        let Some(recorder) = self.history_recorder.clone() else {
            return Err(anyhow::anyhow!("no history recorder"));
        };
        let session_id = self.session_id().to_string();
        let started = Instant::now();
        self.emit_compact_event(events::compacting(&session_id));
        let pre_tokens: u64 = entries.iter().map(crate::history::entry_tokens).sum();
        let summarize_end = entries.len().saturating_sub(keep);
        let summarize_entries: Vec<HistoryEntry> = entries.into_iter().take(summarize_end).collect();
        let spinner = crate::tool_render::Spinner::start(self.tool_events_visible(), crate::tool_render::COMPACTING_LABEL);
        // 子代理不呼叫共用的壓縮標籤，避免與主對話混在一起。
        let progress = (!self.is_subagent).then(crate::stream_status::compacting);
        let instructions = self.auto_turn.instructions.take();
        let result = compact::summarize(summarize_entries, instructions.as_deref(), &budget, self).await;
        drop(progress);
        if let Some(spinner) = spinner {
            spinner.stop().await;
        }
        let summary = match result {
            Ok(summary) => summary,
            Err(e) => {
                self.emit_compact_event(events::result(&session_id, false));
                return Err(failure(e));
            }
        };
        let carried = self.carried(&recorder, budget.window);
        let done = match commit_summary(
            &recorder,
            &summary,
            pre_tokens,
            started,
            "auto",
            mid_turn,
            keep,
            carried.clone(),
        ) {
            Ok(done) => done,
            Err(e) => {
                self.emit_compact_event(events::result(&session_id, false));
                return Err(failure(e));
            }
        };
        self.auto_turn.thrash.compacted();
        // 壓縮成功後才重新載入指示檔（裁決 12）：下一次請求就用磁碟上的新內容。
        self.reload_claude_md();
        messages.clear();
        if let Some(system_prompt) = self.system_text() {
            messages.push(Generation { thinking: Vec::new(), usage: None, text: system_prompt, tool_calls: Vec::new() });
        }
        messages.push(HistoryEntry::Injected { text: done.text.clone() }.to_generation());
        messages.extend(preserved);
        if let Some(c) = &carried {
            messages.push(HistoryEntry::Injected { text: c.clone() }.to_generation());
        }
        self.emit_compact_event(events::result(&session_id, true));
        self.emit_compact_event(events::boundary(&session_id, "auto", done.pre_tokens, done.post_tokens, done.duration_ms));
        self.emit_compact_event(events::summary(&session_id, &summary.text));
        Ok(())
    }

    /// 回合開始：重設本回合的壓縮狀態，並在新訊息寫入紀錄之前檢查（裁決 2；新訊息只計入估算）。
    pub(crate) async fn compact_turn_start(&mut self, messages: &mut Vec<Generation>, prompt: &str) -> Result<(), anyhow::Error> {
        self.auto_turn = AutoCompactTurn::default();
        let pending: Vec<String> = self.earlier_prompts.iter().cloned().chain(std::iter::once(prompt.to_string())).collect();
        self.auto_compact_before_request(messages, Some(&pending), false).await
    }

    /// 回合中途：先檢查自動壓縮，再加入中途訊息；中途訊息在壓縮之後加入，所以逐字保留且只出現一次（裁決 2）。
    pub(crate) async fn compact_mid_turn(&mut self, messages: &mut Vec<Generation>) -> Result<(), anyhow::Error> {
        self.auto_compact_before_request(messages, None, true).await?;
        self.push_mid_turn_messages(messages).await;
        Ok(())
    }

    /// stream-json 事件（只在有 `event_sink` 時送出）。子代理不送事件，否則
    /// 使用 `--forward-subagent-text` 時子代理的 `compact_boundary` 會被當成主對話的。
    fn emit_compact_event(&mut self, event: serde_json::Value) {
        if self.is_subagent {
            return;
        }
        if let Some(sink) = self.event_sink.as_mut() {
            sink(event);
        }
    }
}

#[cfg(test)]
mod tests;
