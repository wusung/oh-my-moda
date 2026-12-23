//! `keybindings` 區段的資料結構。

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct KeybindingsSettings {
    /// Keybindings are a map from action to key sequence.
    pub bindings: HashMap<String, String>,
}
