//! Sentinel prefix that marks a persisted assistant text entry so the OpenAI
//! formatter can route it to the `assistant` channel instead of `user`.
//!
//! The prefix lives in `self.history` `Generation.text` only; callers that
//! display or summarise history must strip it (see `strip`). The existing
//! `TOOL_CALL_ID` sentinel (history.rs) follows the same convention.

/// Prefix tagging assistant plain-text entries recovered from persisted
/// history. Injecting these as `Generation{role: assistant}` keeps the
/// assistant/user distinction across the resume path (D-077).
pub const ASSISTANT_TEXT_PREFIX: &str = "\u{0}ommd:assistant-text\u{0}";

/// Prepend the assistant-text sentinel to `text`.
pub fn mark(text: &str) -> String {
    format!("{}{}", ASSISTANT_TEXT_PREFIX, text)
}

/// Strip the assistant-text sentinel from `text`. Returns `None` when the
/// prefix is absent (plain user text, tool result, truncation marker, ...).
pub fn strip(text: &str) -> Option<&str> {
    text.strip_prefix(ASSISTANT_TEXT_PREFIX)
}

/// Resolve the OpenAI role + content for a history entry whose `tool_calls`
/// are empty.
///
/// Judgement order: TRUNCATION marker → assistant-text prefix → first message
/// with system prompt → plain user.
pub fn plain_role(text: &str, first_with_system: bool) -> (&'static str, String) {
    if let Some(rest) = text.strip_prefix(crate::history::TRUNCATION_MARKER_PREFIX) {
        return ("system", rest.to_string());
    }
    if let Some(rest) = strip(text) {
        return ("assistant", rest.to_string());
    }
    if first_with_system {
        return ("system", text.to_string());
    }
    ("user", text.to_string())
}

#[cfg(test)]
mod tests;
