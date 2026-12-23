//! REQ-051 FR-051-08：safe mode 啟動提示。內容必須與實際停用、保留的項目一致
//!（停用清單在 config 的 `settings/safe_mode.rs`；MCP、AGENTS.md、`--agents` 的停用屬 SA-334）。

use std::path::Path;

const NOTICE: &str = "Safe mode: custom configuration is disabled (hooks, plugins, skills, keybindings in settings files, custom output styles, status line). \
Still in effect: permission rules and permission mode, model and other general settings, AGENTS.md, MCP servers, --agents. \
Allow rules from project settings are not applied. Restart without --safe-mode to turn it off.";

/// 啟用 safe mode 時印到 stderr；stdout 不受影響。
pub(crate) fn print() {
    let managed = oh_my_moda_config::managed_path::managed_settings_path();
    eprintln!("{}", render(managed.as_deref()));
}

fn render(managed: Option<&Path>) -> String {
    let Some(path) = managed else { return NOTICE.to_string() };
    format!(
        "{NOTICE}\nManaged settings ({}) still apply: permission rules, mode restrictions, model and MCP restrictions, hooks, status line.",
        path.display()
    )
}
