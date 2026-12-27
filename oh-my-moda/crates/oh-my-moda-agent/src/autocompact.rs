//! Autocompact: automatically compress context when it reaches a threshold.
//!
//! Reads `settings.context.autocompact` (the auto-compact window, REQ-094;
//! startup resolves flag > env > settings `autoCompactWindow` > default 50%
//! into this field, `/autocompact` updates it live):
//! - `"<N>"` / `"<N>k"` / `"tokens:<N>"` — compress when history >= N tokens
//!   (capped at the context window)
//! - `"<P>%"` — compress at P% of the context window; `"auto"` — 50%
//! - `"0"` — auto-compact off; a notice asks for `/compact` once the window is full
//! - `""` / `"disabled"` / unparsable — disabled
//!
//! Compression replaces older history turns with a single summary entry,
//! keeping the most recent turns intact so the session continues without
//! losing overall context.

use oh_my_moda_config::autocompact_window::{
    parse_window, AutocompactWindow, ASSUMED_CONTEXT_WINDOW, DEFAULT_PERCENT,
};
use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, ToolCall};
use crate::history::{estimate_tokens, thinking_tokens};

/// NFR-094-03：自動壓縮關閉且上下文已滿時的明確提示。
pub const OFF_FULL_NOTICE: &str =
    "ommd: 自動壓縮已關閉（auto-compact window = 0），上下文已達窗口上限；請以 /autocompact 重新開啟，或以 /clear 開啟新對話；/clear 不保留對話內容。";

/// Parsed autocompact configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutocompactConfig {
    /// Unset or unparsable: no compaction, no notice.
    Disabled,
    /// Explicit `0`: auto-compact off (FR-094-03).
    Off,
    /// `auto`: default window (50%).
    Auto,
    Percent(u8),
    Tokens(u64),
}

impl AutocompactConfig {
    /// Compaction threshold in tokens for the given context window.
    pub fn threshold(&self, context_window: u64) -> Option<u64> {
        let window = match self {
            AutocompactConfig::Disabled | AutocompactConfig::Off => return None,
            AutocompactConfig::Auto => AutocompactWindow::Percent(DEFAULT_PERCENT),
            AutocompactConfig::Percent(p) => AutocompactWindow::Percent(*p),
            AutocompactConfig::Tokens(n) => AutocompactWindow::Tokens(*n),
        };
        window.effective_tokens(context_window)
    }
}

/// Parse `settings.context.autocompact` into a config.
pub fn parse_autocompact(value: &str) -> AutocompactConfig {
    let v = value.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("disabled") {
        return AutocompactConfig::Disabled;
    }
    if v.eq_ignore_ascii_case("auto") {
        return AutocompactConfig::Auto;
    }
    match parse_window(v) {
        Ok(AutocompactWindow::Off) => AutocompactConfig::Off,
        Ok(AutocompactWindow::Percent(p)) => AutocompactConfig::Percent(p),
        Ok(AutocompactWindow::Tokens(n)) => AutocompactConfig::Tokens(n),
        Err(_) => AutocompactConfig::Disabled,
    }
}

/// Estimate tokens for one `Generation`.
fn generation_tokens(g: &Generation) -> u64 {
    let mut t = estimate_tokens(&g.text) + thinking_tokens(&g.thinking);
    for tc in &g.tool_calls {
        t += estimate_tokens(&tc.id)
            + estimate_tokens(&tc.name)
            + estimate_tokens(&tc.args.to_string())
            + 8;
    }
    t.saturating_add(4) // per-message overhead
}

/// Total token usage of a history slice.
fn history_tokens(history: &[Generation]) -> u64 {
    history.iter().map(generation_tokens).sum()
}

/// Compress history: keep the most recent `keep` entries, summarizing older
/// ones into a single summary entry at the front.
fn compress_history(history: &[Generation], keep: usize) -> Vec<Generation> {
    if history.is_empty() || keep >= history.len() {
        return history.to_vec();
    }
    let split = history.len() - keep;
    let older = &history[..split];
    let recent = &history[split..];
    let older_tokens = history_tokens(older);
    let summary = format!(
        "[context compressed: {} older message(s) (~{} tokens) summarized]",
        older.len(),
        older_tokens
    );
    let mut result = Vec::with_capacity(recent.len() + 1);
    result.push(Generation {
        thinking: Vec::new(), usage: None,
        text: summary,
        tool_calls: Vec::new(),
    });
    result.extend(recent.iter().cloned());
    result
}

/// Apply autocompact to `history` in place according to `settings`.
/// Returns `true` if compression was performed.
pub(crate) fn apply_autocompact(settings: &Settings, history: &mut Vec<Generation>) -> bool {
    let config = parse_autocompact(&settings.context.autocompact);
    apply_with_window(&config, history, ASSUMED_CONTEXT_WINDOW)
}

impl crate::loop_::AgenticLoop {
    /// 回合開始時視需要壓縮歷史，並在會話紀錄標記位置（D-243）。
    pub(crate) fn autocompact_history(&mut self) {
        let before_len = self.history.len();
        let before_tokens = history_tokens(&self.history);
        if apply_autocompact(&self.settings, &mut self.history) {
            if let Some(recorder) = &self.history_recorder {
                recorder.mark_compacted();
            }
            // D-205：自動壓縮移除訊息時，說明移除幾則且沒有保留摘要。
            // 互動模式印在對話區（stdout），`-p` 印到 stderr；stdout 與結束碼不變，不印對話內容。
            let after_len = self.history.len();
            let after_tokens = history_tokens(&self.history);
            let removed = before_len.saturating_sub(after_len);
            let removed_tokens = before_tokens.saturating_sub(after_tokens);
            if removed > 0 {
                let notice = format!(
                    "ommd: autocompact: {} older message(s) removed (~{} tokens); no summary kept",
                    removed, removed_tokens
                );
                if self.render_tool_events {
                    println!("{notice}");
                } else {
                    eprintln!("{notice}");
                }
            }
        }
    }
}

/// NFR-094-03：自動壓縮關閉（`0`）且用量已達窗口時需提示使用者。
pub fn off_notice_due(config: &AutocompactConfig, used: u64, context_window: u64) -> bool {
    *config == AutocompactConfig::Off && used >= context_window
}

/// Apply autocompact against an explicit context window (testable core).
fn apply_with_window(config: &AutocompactConfig, history: &mut Vec<Generation>, context_window: u64) -> bool {
    let used = history_tokens(history);
    let Some(threshold) = config.threshold(context_window) else {
        if off_notice_due(config, used, context_window) {
            eprintln!("{OFF_FULL_NOTICE}");
        }
        return false;
    };
    if used < threshold {
        return false;
    }
    // Keep the most recent quarter of entries (at least 1), compress the rest.
    let keep = (history.len() / 4).max(1);
    let compressed = compress_history(history, keep);
    *history = compressed;
    true
}

#[cfg(test)]
mod tests;
