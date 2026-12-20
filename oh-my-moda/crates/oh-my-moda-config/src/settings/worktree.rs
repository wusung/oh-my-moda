use serde::Deserialize;

/// Worktree configuration (REQ-189 FR-189-07).
#[derive(Debug, Deserialize, Clone, Default, PartialEq)]
pub struct WorktreeSettings {
    /// `fresh`（預設，以目前主分支最新為基礎）或 `head`（以當前 HEAD 為基礎）。
    #[serde(default = "default_base_ref")]
    pub base_ref: String,
}

fn default_base_ref() -> String {
    "fresh".to_string()
}
