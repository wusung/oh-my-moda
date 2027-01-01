//! `permissions` 區段的資料結構。

use serde::Deserialize;
use super::{PermissionMode, PermissionPrompts};
use crate::path_rules::RuleSources;
use crate::permission_gate;

fn default_plans_directory() -> String {
    "~/.moda/plans".to_string()
}
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct PermissionsSettings {
    /// Permission mode for the agent.
    #[serde(default)]
    pub mode: PermissionMode,
    /// Who answers permission prompts for the agent.
    #[serde(default)]
    pub prompts: PermissionPrompts,
    /// List of allowed commands (for bash tool). Empty means all allowed (not recommended for production).
    #[serde(default)]
    pub allow: Vec<String>,
    /// List of denied commands.
    #[serde(default)]
    pub deny: Vec<String>,
    /// List of commands requiring interactive confirmation (命中即詢問；非互動環境拒絕)。
    #[serde(default)]
    pub ask: Vec<String>,
    /// REQ-128 `permissions.denyInsteadOfPrompting`：true 將等待提示的呼叫改為直接拒絕，回合繼續。
    #[serde(default, rename = "denyInsteadOfPrompting")]
    pub deny_instead_of_prompting: bool,
    #[serde(default)]
    #[serde(rename = "disableBypassPermissionsMode")]
    pub disable_bypass_permissions_mode: permission_gate::GateValue,
    #[serde(default)]
    #[serde(rename = "disableAutoMode")]
    pub disable_auto_mode: permission_gate::GateValue,
    /// Directory for saving plan files (default: "~/.moda/plans")
    #[serde(default = "default_plans_directory", rename = "plansDirectory", alias = "plans_directory")]
    pub plans_directory: String,
    /// 設為 true 時整體封鎖所有寫入工作樹外的檔案嘗試（REQ-189 FR-189-10）。
    #[serde(default)]
    pub block_writes_outside_working_directories: bool,
    /// REQ-043：`--print` 執行（無終端回答者；`host` 只由 `prompt_tool` 回答）。僅 CLI 設定。
    #[serde(skip)]
    pub headless: bool,
    /// 遠端控制的工作階段：本機即使有終端機，回合也不是由坐在終端機前的人驅動（D-406）。僅程式設定。
    #[serde(skip)]
    pub remote: bool,
    /// REQ-043 FR-043-04：`--permission-prompt-tool mcp__<server>__<tool>`。僅 CLI 設定。
    #[serde(skip)]
    pub prompt_tool: Option<String>,
    /// deny、ask 中有看不懂的 `Read(…)` 規則。無效的規則載入時已從清單剔除，唯讀命令的判定仍須知道（D-172）。
    #[serde(skip)]
    pub unclear_read_rule: bool,
    /// 每條規則來自哪個設定檔；決定單一斜線的起點與 `!` 例外（SA-322）。清單中沒有記錄的規則視為會話中新增。
    #[serde(skip)]
    pub sources: RuleSources,
}

impl Default for PermissionsSettings {
    fn default() -> Self {
        Self {
            mode: Default::default(),
            prompts: Default::default(),
            allow: Vec::new(),
            deny: Vec::new(),
            ask: Vec::new(),
            deny_instead_of_prompting: false,
            disable_bypass_permissions_mode: Default::default(),
            disable_auto_mode: Default::default(),
            plans_directory: default_plans_directory(),
            block_writes_outside_working_directories: false,
            headless: false,
            remote: false,
            prompt_tool: None,
            unclear_read_rule: false,
            sources: RuleSources::default(),
        }
    }
}

#[cfg(test)]
mod tests;
