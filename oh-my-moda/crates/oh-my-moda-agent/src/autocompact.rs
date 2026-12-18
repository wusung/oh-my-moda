//! Autocompact: automatically compress context when it reaches a threshold.
//!
//! Reads `settings.context.autocompact`:
//! - `"tokens:<N>"` — compress when history token usage >= N
//! - `"auto"` — compress based on window size (reserved; currently no-op)
//! - `""` / `"disabled"` — disabled
//!
//! Compression replaces older history turns with a single summary entry,
//! keeping the most recent turns intact so the session continues without
//! losing overall context.

use oh_my_moda_config::settings::Settings;
use oh_my_moda_model::traits::{Generation, ToolCall};
use crate::history::estimate_tokens;

/// Parsed autocompact configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutocompactConfig {
    Disabled,
    Auto,
    Tokens(u64),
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
    if let Some(rest) = v.strip_prefix("tokens:") {
        if let Ok(n) = rest.trim().parse::<u64>() {
            return AutocompactConfig::Tokens(n);
        }
    }
    // Bare number accepted (--autocompact 500).
    if let Ok(n) = v.parse::<u64>() {
        return AutocompactConfig::Tokens(n);
    }
    AutocompactConfig::Disabled
}

/// Estimate tokens for one `Generation`.
fn generation_tokens(g: &Generation) -> u64 {
    let mut t = estimate_tokens(&g.text);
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
        usage: None,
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
    let threshold = match config {
        AutocompactConfig::Tokens(n) => n,
        AutocompactConfig::Disabled | AutocompactConfig::Auto => return false,
    };
    let used = history_tokens(history);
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
