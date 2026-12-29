//! REQ-310 裁決 13：`-p` 的 `result` 計入自動壓縮的摘要用量。
//! 摘要請求期間事件 sink 已移除，`compact_boundary` 也不帶用量，因此改從會話紀錄的 `compaction_state().usages` 補上。

use super::PrintStats;
use oh_my_moda_agent::agent::Agent;
use std::sync::{Arc, Mutex};

/// 回合開始前的摘要用量筆數（之後以 [`add_since`] 只計新增的）。
pub(super) fn mark(agent: &Agent) -> usize {
    agent.history_recorder.as_ref().map_or(0, |r| r.compaction_state().usages.len())
}

/// 把 `mark` 之後新增的摘要用量加入 `stats`（與主請求的 input／output 相同口徑）。
pub(super) fn add_since(agent: &Agent, mark: usize, stats: &Arc<Mutex<PrintStats>>) {
    let Some(recorder) = agent.history_recorder.as_ref() else { return };
    let usages = recorder.compaction_state().usages;
    let mut s = stats.lock().unwrap_or_else(|e| e.into_inner());
    for u in usages.iter().skip(mark) {
        s.input_tokens += u.input_tokens;
        s.output_tokens += u.output_tokens;
    }
}
