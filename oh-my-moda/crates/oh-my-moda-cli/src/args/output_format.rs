//! `--output-format` 的值（REQ-012 FR-012-09、REQ-031 FR-031-06）。

/// 無效值以 1 結束，訊息與 Claude Code 相同。互動模式也檢查，有效值則不生效。
pub(crate) fn check(value: &str) {
    if !matches!(value, "text" | "json" | "stream-json") {
        let shown = oh_my_moda_agent::terminal_text::for_stderr(value);
        eprintln!("error: option '--output-format <format>' argument '{shown}' is invalid. Allowed choices are text, json, stream-json.");
        std::process::exit(1);
    }
}
