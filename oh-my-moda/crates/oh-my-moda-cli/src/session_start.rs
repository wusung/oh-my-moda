//! `SessionStart` hook 的結果轉成 CLI 的通知（`-p` 與互動模式共用）。

use crate::prompt_hook::Notice;
use oh_my_moda_agent::terminal_text::strip_terminal_controls;
use oh_my_moda_hooks::SessionStartOutcome;

/// 把 `SessionStartOutcome` 轉成 `Notice` 清單：順序為警告、失敗、`systemMessage`；
/// 文字都經 `strip_terminal_controls`；`systemMessage` 格式為 `SessionStart says: <文字>`。
pub fn notices(outcome: &SessionStartOutcome) -> Vec<Notice> {
    let mut out = Vec::new();
    for text in &outcome.warnings {
        out.push(Notice::Warning(strip_terminal_controls(text)));
    }
    for text in &outcome.failures {
        out.push(Notice::Failure(strip_terminal_controls(text)));
    }
    for text in &outcome.system_messages {
        out.push(Notice::System(format!("SessionStart says: {}", strip_terminal_controls(text))));
    }
    out
}
