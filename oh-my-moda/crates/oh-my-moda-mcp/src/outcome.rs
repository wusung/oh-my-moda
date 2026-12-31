//! 結果不明的說明（REQ-319 FR-319-10）：`tools/call` 逾時、中斷或送出後斷線時，訊息要說明工具可能已執行。
//! HTTP 與 stdio 共用。

pub(crate) const OUTCOME_UNKNOWN: &str = "The outcome is unknown: the tool may have run. Check before calling it again.";

/// 結果不明的說明：只有 `tools/call` 可能已經執行。其他方法回空字串。
pub(crate) fn outcome_note(method: &str) -> &'static str {
    if method == "tools/call" {
        OUTCOME_UNKNOWN
    } else {
        ""
    }
}

/// 在訊息後加上 [`outcome_note`]（有的話）。
pub(crate) fn with_outcome(mut msg: String, method: &str) -> String {
    let note = outcome_note(method);
    if !note.is_empty() {
        msg.push(' ');
        msg.push_str(note);
    }
    msg
}
