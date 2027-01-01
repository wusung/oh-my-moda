//! REQ-043：`--print` 的權限提示回答者（`--permission-prompts host|none`、`--permission-prompt-tool`）。

use oh_my_moda_config::settings::Settings;

/// 標記 `--print`（headless）並套用 `--permission-prompt-tool`。
///
/// 未帶 `--permission-prompts` 時預設 `host`（CC 預設）：沒有 prompt tool 就拒絕需要核准的呼叫。
/// prompt tool 的 server 是否已設定，在登記 MCP 時檢查（`tools::register_mcp_tools`）。
pub(super) fn apply(mut settings: Settings, prompt_tool: Option<&str>) -> Settings {
    settings.permissions.headless = true;
    if let Some(tool) = prompt_tool {
        settings.permissions.prompt_tool = Some(tool.to_string());
    }
    settings
}
