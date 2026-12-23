//! 把會話紀錄放進一次回合（REQ-010；D-198 自 `agent.rs` 的 `run` 拆出，內容不變）。

use super::{Agent, AgenticLoop};

impl Agent {
    pub(super) fn inject_history(&self, loop_: &mut AgenticLoop) {
        // REQ-010: inject resumed session history between the system prompt and
        // the current user input. History comes from the recorder snapshot,
        // truncated to the configured budget (drops oldest whole turns first,
        // keeping tool_use/tool_result pairs intact).
        if let Some(recorder) = &self.history_recorder {
            let history = recorder.snapshot();
            let budget = crate::history::resolve_history_budget();
            let outcome = crate::history::truncate_to_budget(&history, budget);
            let mut injected: Vec<oh_my_moda_model::traits::Generation> = Vec::with_capacity(outcome.kept.len() + 1);
            if outcome.truncated {
                injected.push(crate::history::truncation_marker(
                    outcome.dropped_messages,
                    outcome.dropped_tokens,
                ));
            }
            injected.extend(outcome.kept.iter().map(|e| e.to_generation()));
            if oh_my_moda_config::env::lookup_env("OMMD_DEBUG").as_deref() == Some("1") {
                let kept_tokens: u64 = outcome.kept.iter().map(crate::history::entry_tokens).sum();
                let budget_label = if budget == u64::MAX {
                    "unlimited".to_string()
                } else {
                    budget.to_string()
                };
                if outcome.truncated {
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens); truncated {} earlier message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        outcome.dropped_messages,
                        outcome.dropped_tokens,
                        budget_label
                    );
                } else {
                    eprintln!(
                        "ommd: history: injected {} message(s) (~{} tokens) [budget: {}]",
                        outcome.kept.len(),
                        kept_tokens,
                        budget_label
                    );
                }
            }
            loop_.history = injected;
            loop_.history_recorder = Some(recorder.clone());
        }
    }
}
