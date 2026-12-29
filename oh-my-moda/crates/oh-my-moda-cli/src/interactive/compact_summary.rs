//! Ctrl+O 查看壓縮摘要全文（SA-347，REQ-310 AC-310-16）。
//!
//! 只在固定底部區閒置時可用；逐行輸出時按鍵由終端處理，讀不到，所以 [`done_line`] 不顯示提示。

#[cfg(unix)]
use oh_my_moda_agent::{terminal_text::strip_terminal_controls, Agent};
#[cfg(unix)]
use std::sync::{Arc, Mutex};

#[cfg(unix)]
const CTRL_O: u8 = 0x0f;

/// 手動壓縮完成時印出的一行。
pub(super) fn done_line() -> &'static str {
    if oh_my_moda_cli::bottom_bar::active() {
        "⎿  Compacted (ctrl+o to see full summary)"
    } else {
        "⎿  Compacted"
    }
}

/// `bytes` 只有 Ctrl+O（按住時會連續收到數個），而且會話有摘要時，回傳要顯示的內容。
/// 摘要是模型產生的文字，須移除終端控制字元。
#[cfg(unix)]
pub(super) fn requested(bytes: &[u8], agent: &Arc<Mutex<Agent>>) -> Option<String> {
    if bytes.is_empty() || bytes.iter().any(|&b| b != CTRL_O) {
        return None;
    }
    let guard = agent.lock().unwrap_or_else(|e| e.into_inner());
    let summary = guard.history_recorder.as_ref()?.compaction_state().summary?;
    let text = strip_terminal_controls(&summary).replace('\t', "    ");
    Some(format!("Compact summary\n\n{}\n", text.trim_end()))
}
