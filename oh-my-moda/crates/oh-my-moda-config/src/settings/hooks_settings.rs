//! `hooks` 區段的資料結構。

use serde::Deserialize;
use std::collections::HashMap;
use super::HookCommand;

/// Claude Code settings.json layout: the top-level `hooks` object maps event
/// names (e.g. "PreToolUse", "Stop") directly to matcher groups:
/// `{"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "..."}]}]}}`
/// `#[serde(transparent)]` makes this wrapper deserialize as that inner map.
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
#[serde(transparent)]
pub struct HooksSettings {
    /// Map from event name to matcher groups.
    pub hooks: HashMap<String, Vec<HookMatcher>>,
}
/// Default matcher: matches every tool (`*`).
fn default_hook_matcher() -> String {
    "*".to_string()
}
/// One matcher group for a hook event. `matcher` is a regex searched against
/// the (Claude Code style) tool name; missing/empty means match everything.
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct HookMatcher {
    /// Regex matched against the tool name (search, not full match). Defaults to `*`.
    #[serde(default = "default_hook_matcher")]
    pub matcher: String,
    /// Hook commands to run when the matcher matches.
    #[serde(default)]
    pub hooks: Vec<HookCommand>,
}
impl Default for HookMatcher {
    fn default() -> Self {
        Self {
            matcher: default_hook_matcher(),
            hooks: Vec::new(),
        }
    }
}
