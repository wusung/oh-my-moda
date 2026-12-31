//! 子代理自己的對話紀錄（REQ-310 FR-310-30）：有紀錄器才會自動壓縮，內容不進主對話。

use crate::agent::Agent;
use crate::history::HistoryRecorder;

/// 給剛建立、還沒執行的子代理一個新的紀錄器。
pub(crate) fn recorded(mut agent: Agent) -> Agent {
    agent.history_recorder = Some(HistoryRecorder::in_memory());
    agent
}
