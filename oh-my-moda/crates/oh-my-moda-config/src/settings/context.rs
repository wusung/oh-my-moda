use serde::Deserialize;

/// Context management configuration
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct ContextSettings {
    /// Enable automatic context compaction. Can be "auto", "tokens:<threshold>", or "disabled"
    #[serde(default)]
    pub autocompact: String,
    /// Auto-compact window: how many tokens to retain after compaction.
    /// Token count (`100000`, `500k`) or context percentage (`50%`, percent sign required);
    /// `0` disables auto-compaction. `None` = unset (effective default 50%, REQ-094).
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
