//! 把會話紀錄放進一次回合（REQ-010；D-198 自 `agent.rs` 的 `run` 拆出，內容不變）。

use super::{Agent, AgenticLoop};
use crate::loop_::keep_latest;

impl Agent {
    /// 把 `history_recorder` 的對話放進 `loop_`，並讓 `loop_` 把新內容記到同一個紀錄器。每個回合之前呼叫一次。
    pub fn inject_history(&self, loop_: &mut AgenticLoop) {
        // REQ-010: inject resumed session history between the system prompt and
        // the current user input. History comes from the recorder snapshot,
        // truncated to the configured budget (drops oldest whole turns first,
        // keeping tool_use/tool_result pairs intact).
        if let Some(recorder) = &self.history_recorder {
            let mut history = recorder.snapshot();
            keep_latest(&mut history);
            let budget = crate::history::resolve_history_budget();
            // REQ-310 裁決 6：有壓縮時第一筆是摘要，固定保留且其大小計入預算。
            let pinned = usize::from(recorder.compaction_state().summary.is_some());
            let outcome = crate::history::truncate_to_budget_pinned(&history, pinned, budget);
            let mut injected: Vec<oh_my_moda_model::traits::Generation> = Vec::with_capacity(outcome.kept.len() + 1);
            if outcome.truncated {
                // 截斷標記放在摘要之後。
                injected.extend(outcome.kept[..pinned].iter().map(|e| e.to_generation()));
                injected.push(crate::history::truncation_marker(
                    outcome.dropped_messages,
                    outcome.dropped_tokens,
                ));
                injected.extend(outcome.kept[pinned..].iter().map(|e| e.to_generation()));
                // D-205：預算截斷提示，每次恢復只顯示一次。
                // 互動模式印在對話區（stdout），`-p` 印到 stderr；stdout 與結束碼不變，不印對話內容。
                if self
                    .history_budget_notice_shown
                    .fetch_or(true, std::sync::atomic::Ordering::SeqCst)
                {
                    // 已顯示過，不重複
                } else {
                    let notice = format!(
                        "ommd: history: {} earlier message(s) (~{} tokens) omitted to fit the history budget; set OMMD_HISTORY_BUDGET to raise the limit",
                        outcome.dropped_messages, outcome.dropped_tokens
                    );
                    if self.render_tool_events {
                        println!("{notice}");
                    } else {
                        oh_my_moda_config::terminal_output::print(|| eprintln!("{notice}"));
                    }
                }
            } else {
                injected.extend(outcome.kept.iter().map(|e| e.to_generation()));
            }
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                let kept_tokens: u64 = outcome.kept.iter().map(crate::history::entry_tokens).sum();
                let budget_label = if budget == u64::MAX {
                    "unlimited".to_string()
                } else {
                    budget.to_string()
                };
                if outcome.truncated {
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens); truncated {} earlier message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        outcome.dropped_messages,
                        outcome.dropped_tokens,
                        budget_label
                    ));
                } else {
                    oh_my_moda_config::terminal_output::print(|| eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        budget_label
                    ));
                }
            }
            loop_.history = injected;
            loop_.history_recorder = Some(recorder.clone());
        }
        // 沒有會話紀錄時也要交給迴圈（SA-346）。
        loop_.prompt_contexts = self.prompt_inputs.take_contexts();
    }
}

#[cfg(test)]
mod tests;
