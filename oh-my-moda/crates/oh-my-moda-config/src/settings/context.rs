use serde::Deserialize;

/// Context management configuration
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct ContextSettings {
    /// Enable automatic context compaction. Can be "auto", "tokens:<threshold>", or "disabled"
    #[serde(default)]
    pub autocompact: String,
    /// Auto-compact window: how many tokens to retain after compaction.
    /// Token count (`100000`, `500k`) or context percentage (`50%`, percent sign required);
    /// `0` disables auto-compaction. `None` = unset (effective default `auto`: the whole context window, REQ-310 FR-310-07).
    #[serde(default)]
    #[serde(rename = "autoCompactWindow")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_compact_window: Option<String>,
    /// Maximum summary length as percentage of original (0-100)
    #[serde(default = "ContextSettings::default_summary_length")]
    pub summary_length: u8,
    /// Whether to preserve /remember items during compaction
    #[serde(default = "ContextSettings::default_preserve_remember")]
    pub preserve_remember: bool,
}

impl ContextSettings {
    fn default_summary_length() -> u8 {
        30 // 30% of original length by default
    }

    fn default_preserve_remember() -> bool {
        true
    }
}

impl Default for ContextSettings {
    fn default() -> Self {
        Self {
            autocompact: String::default(),
            auto_compact_window: None,
            summary_length: Self::default_summary_length(),
            preserve_remember: Self::default_preserve_remember(),
        }
    }
}

#[cfg(test)]
mod tests;
