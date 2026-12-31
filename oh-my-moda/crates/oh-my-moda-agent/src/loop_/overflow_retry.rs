//! 主請求因上下文超限被端點拒絕時，壓縮後重送一次（REQ-310 FR-310-08、FR-310-08a、FR-310-16）。
//! `run` 與 `run_streaming` 都由 [`AgenticLoop::request_generation`] 送出主請求；收尾與摘要請求不走這裡。

use super::auto_compact::enabled;
use super::generate::TurnFallback;
use super::{debug_tools, AgenticLoop};
use crate::compact::auto;
use crate::compact::SummaryBudget;
use crate::history::{assistant_text, entry_tokens, estimate_tokens, HistoryEntry};
use crate::run_budget;
use anyhow::{anyhow, bail};
use oh_my_moda_config::autocompact_window::ASSUMED_CONTEXT_WINDOW;
use oh_my_moda_model::context_overflow::is_overflow;
use oh_my_moda_model::error::preserved_output_of;
use oh_my_moda_model::traits::Generation;

const FAR_AS_POSSIBLE: &str = "Prompt is too long · compacted as far as it can go, but the request is still";

impl AgenticLoop {
    /// 組請求並送出；超限時壓縮並重送一次。回傳值與 `generate_with_preserved` 相同。
    pub(super) async fn request_generation(
        &mut self,
        messages: &mut Vec<Generation>,
        spinner: bool,
        fallback: &mut TurnFallback,
    ) -> Result<(Generation, Option<&'static str>), anyhow::Error> {
        let mut result = self.send_main_request(messages, spinner, fallback).await;
        if let Some(error) = result.as_ref().err().filter(|e| recoverable(e)) {
            if self.history_recorder.is_some() {
                // 只用於訊息；先取出文字，之後不再借用 `result`。
                let text = format!("{error:#}");
                self.compact_after_overflow(messages, &text).await?;
                result = self.send_main_request(messages, spinner, fallback).await;
                if let Some(error) = result.as_ref().err().filter(|e| recoverable(e)) {
                    let text = format!("{error:#}");
                    return Err(self.still_too_long(messages, &text).await);
                }
            }
        }
        let (generation, notice) = self.generate_with_preserved(result)?;
        if let Err(exceeded) = run_budget::check() {
            // 回覆照常寫入紀錄，之後可以接回會話；要求的工具不執行（SA-034）。
            self.record_assistant_tool_calls(messages, &generation);
            generation.tool_calls.iter().for_each(|call| self.record_tool_result(&call.id, run_budget::NOT_EXECUTED, true));
            return Err(exceeded.into());
        }
        Ok((generation, notice))
    }

    async fn send_main_request(
        &mut self,
        messages: &mut Vec<Generation>,
        spinner: bool,
        fallback: &mut TurnFallback,
    ) -> Result<Generation, anyhow::Error> {
        let prompt = self.next_request(messages);
        let tools = debug_tools::announce(self.refreshed_tool_definitions().await);
        self.generate_with_spinner(spinner, &prompt, &tools, fallback).await
    }

    /// 壓縮尚未回答的訊息之前的內容。`Err` 表示不能恢復，回合以該錯誤結束。
    async fn compact_after_overflow(&mut self, messages: &mut Vec<Generation>, error: &str) -> Result<(), anyhow::Error> {
        let Some(recorder) = self.history_recorder.clone() else { return Ok(()) };
        let window = self.context_window().await;
        let setting = auto::window_setting(&self.settings.context.autocompact);
        if !enabled() || auto::effective_window(setting, window).is_none() {
            bail!(self.disabled_text());
        }
        let entries = recorder.snapshot();
        let base = self.compaction_base_tokens();
        let answered = |e: &HistoryEntry| matches!(e, HistoryEntry::Assistant { .. } | HistoryEntry::ToolResult { .. });
        let Some(last) = entries.iter().rposition(answered) else {
            if recorder.compaction_state().summary.is_some() {
                return Err(self.still_too_long(messages, error).await);
            }
            let conversation: u64 = entries.iter().map(entry_tokens).sum();
            let most = if base > conversation { "the system prompt and tools" } else { "the conversation itself" };
            bail!("Prompt is too long · nothing to compact: most of the request is {most}");
        };
        match self.pre_compact("auto", None).await {
            Ok(instructions) => self.auto_turn.instructions = instructions,
            Err(message) => {
                self.note_compact_hook(&message);
                bail!("Prompt is too long");
            }
        }
        if self.auto_turn.thrashing() {
            bail!(auto::THRASH_MESSAGE);
        }
        let keep = entries.len() - last - 1;
        let mid_turn = matches!(entries.last(), Some(HistoryEntry::ToolResult { .. }));
        let budget = SummaryBudget::new(window, base, auto::measure(&entries, 0, base).scale());
        let preserved = unanswered(messages);
        self.auto_compact_with_entries(messages, entries, keep, mid_turn, budget, preserved).await
    }

    /// 自動壓縮關閉時的訊息（FR-310-10）。子代理一律 `Prompt is too long`（`/clear`
    /// 對子代理沒有意義，且子代理不主導主對話的壓縮決策）。
    fn disabled_text(&self) -> &'static str {
        if self.is_subagent {
            return "Prompt is too long";
        }
        if self.settings.permissions.headless {
            "Prompt is too long"
        } else if crate::compact::disabled() {
            "Context limit reached · /clear to continue"
        } else {
            "Context limit reached · /compact or /clear to continue"
        }
    }

    /// 已壓縮到底仍超限。數字優先取自端點的錯誤文字，其次用估算；估算沒有超過窗口時不寫數字。
    async fn still_too_long(&self, messages: &[Generation], error: &str) -> anyhow::Error {
        let window = self.context_window().await;
        let estimate = || self.compaction_base_tokens() + messages.iter().map(|m| estimate_tokens(&m.text)).sum::<u64>();
        let (used, limit) = reported_tokens(error).unwrap_or_else(|| (estimate(), window));
        if used <= limit {
            return anyhow!("{FAR_AS_POSSIBLE} over the context limit");
        }
        anyhow!("{FAR_AS_POSSIBLE} about {}k tokens, over the {}k context limit", used.div_ceil(1000), limit / 1000)
    }

    async fn context_window(&self) -> u64 {
        self.model.context_window().await.map_or(ASSUMED_CONTEXT_WINDOW, u64::from)
    }
}

/// 上下文超限，而且沒有斷線時保留的內容。
fn recoverable(error: &anyhow::Error) -> bool {
    is_overflow(error) && preserved_output_of(error).is_none()
}

/// 最後一則助手訊息或工具結果之後的訊息。背景工作通知等只在 `messages`，所以不能由紀錄的筆數推算。
fn unanswered(messages: &[Generation]) -> Vec<Generation> {
    let answered = |m: &Generation| {
        !m.tool_calls.is_empty()
            || ["\x00TOOL_CALL_ID:", "\x00TOOL_CALL_ERROR:"].iter().any(|p| m.text.starts_with(p))
            || assistant_text::plain_role(&m.text, false).0 == "assistant"
    };
    // 沒有時從第 1 則起：第 0 則是 system prompt，壓縮後會重新放入。
    let start = messages.iter().rposition(answered).map_or(1, |i| i + 1);
    messages.get(start..).unwrap_or_default().to_vec()
}

/// 錯誤文字中 `<N> tokens > <M>` 的兩個數字。
fn reported_tokens(error: &str) -> Option<(u64, u64)> {
    let (before, after) = error.split_once(" tokens > ")?;
    let used = before.rsplit(|c: char| !c.is_ascii_digit()).next()?;
    let limit = after.split(|c: char| !c.is_ascii_digit()).next()?;
    Some((used.parse().ok()?, limit.parse().ok()?))
}

#[cfg(test)]
mod tests;
